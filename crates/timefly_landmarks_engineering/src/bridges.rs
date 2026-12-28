//! Suspension bridges (landmark plan D5 "Engineering", Tasks 13–14): masonry towers pierced by
//! pointed arches, the main cables hung between them and down to the anchorages, the
//! suspenders and the diagonal stays, the stiffened deck with its trusses and raised
//! promenade, and the masonry approaches running down to the streets (`suspension_bridge`,
//! the Brooklyn Bridge); or, in the `steel` style, painted steel towers of two legs joined by
//! portal struts, a deck stiffened by a truss below the road, concrete anchorages and approach
//! viaducts on concrete piers (the Golden Gate Bridge).
//!
//! Model space as [`super::models`]: `+x` along the bridge from its first end to its second
//! (the entry's yaw), `+z` across, `+y` up from the water (the entry's fixed ground height).
//! The model is centred on its whole length, approaches included, so the footprint's centre is
//! the middle of the two ends, not of the main span.

use crate::prelude::*;
use timefly_core::landmarks::params::bridges::{
    PathSide, SidePaths, SuspensionBridge, SuspensionPaint, TowerStyle,
};

use super::Seat;
use super::models::{Finish, Lod, Model};
use super::parts::{block, face, slab, wire};
use crate::geometry::Builder;

mod promenade;
mod side_paths;

/// The towers' and approaches' granite and limestone.
const MASONRY: [u8; 3] = [176, 166, 146];
/// The shadow inside an arch seen from far off, and the approaches' street arches.
const MASONRY_SHADOW: [u8; 3] = [62, 58, 52];
/// The cables, stays and trusses: the "Brooklyn Bridge Tan" of the city's repainting.
const STEEL: [u8; 3] = [190, 172, 138];
/// The deck's sides and underside.
const DECK: [u8; 3] = [96, 92, 86];
/// The roadways' surface.
const ROAD: [u8; 3] = [74, 74, 76];
/// International Orange, the Golden Gate Bridge's paint.
const INTERNATIONAL_ORANGE: [u8; 3] = [192, 54, 36];
/// The steel style's anchorages, pylons and piers.
const CONCRETE: [u8; 3] = [170, 166, 156];

/// A steel tower's concrete pier rises this far (m) above the water.
const PIER_TOP_M: f32 = 13.0;
/// A steel tower's portal struts: their depth (m), and the share of the leg's length along the
/// bridge they take.
const STRUT_DEPTH_M: f32 = 7.0;
const STRUT_SHARE: f32 = 0.6;
/// A steel tower's legs narrow along the bridge in this many stages to this share of their
/// width at the base.
const LEG_STAGES: usize = 4;
const LEG_TOP_SHARE: f32 = 0.55;
/// A masonry approach's arches stand about this far (m) apart, their piers this thick (m, the
/// least and the most each side of an even arch).
const BAY_M: f32 = 20.0;
const PIER_M: [f32; 2] = [2.8, 5.5];
/// An approach arch's crown is this far (m) under the road, at least this high (m) over the
/// street, and drawn in this many straight pieces.
const CROWN_BELOW_ROAD_M: f32 = 3.0;
const LOWEST_ARCH_M: f32 = 5.0;
const APPROACH_ARCH_PIECES: usize = 6;
/// The concrete piers under a steel approach viaduct stand this far (m) apart.
const VIADUCT_PIER_STEP_M: f32 = 60.0;

/// How far (m) the towers' footings, the anchorages and the approaches reach below the base, so
/// that none floats over a river bed or a street lower than the model assumes.
const FOOTING_M: f32 = crate::RIVER_FOOTING_M;
/// The deck's depth (m) from the road's surface to its underside, outside the trusses.
const DECK_DEPTH_M: f32 = 2.0;
/// How much lower (m) the road meets the towers than it crosses mid-span (the deck's camber).
const CAMBER_M: f32 = 5.2;
/// The cables pass at least this far (m) over the trusses' top chords.
const CABLE_OVER_TRUSS_M: f32 = 1.0;
/// Over how many metres before an anchorage the trusses fade into the masonry.
const TRUSS_FADE_M: f32 = 30.0;
/// The saddles sit this far (m) below the tower's top.
const SADDLE_DROP_M: f32 = 1.5;
/// The cables enter the anchorage this far (m) above its top, and this far (m) in from its
/// river face.
const ANCHOR_ENTRY_M: Vec2 = Vec2::new(2.0, 1.5);
/// A pointed (equilateral) arch's head rises this share of its width above the springing
/// line, in this many straight pieces a side.
const ARCH_HEAD_SHARE: f32 = 0.866;
const ARCH_PIECES: usize = 4;
/// The spacing (m) of the trusses' diagonals, and of the suspenders unless a stage gives
/// theirs.
const SUSPENDER_STEP_M: f32 = 5.0;
/// The deck and the cables are cut into pieces of at most this length (m).
const SEGMENT_M: f32 = 10.0;
/// A cable's collider pieces rise at most this much (m) each, since the fly's boxes turn only
/// about the vertical, or this share of the cable's sag on a longer span, to keep the count
/// of boxes in hand.
const CABLE_COLLIDER_RISE_M: f32 = 2.5;
const CABLE_COLLIDER_RISE_SHARE: f32 = 0.04;
/// The deck's and approaches' collider pieces are at most this long (m), or the longer length
/// on the steel style's flatter, longer deck.
const DECK_COLLIDER_M: f32 = 25.0;
const STEEL_DECK_COLLIDER_M: f32 = 50.0;
/// The most (m) a steel deck's collider piece rises: a level box stands over the road's low end
/// by as much, and stopped the fly in clear air 8 m over the approaches.
const STEEL_DECK_COLLIDER_RISE_M: f32 = 1.0;

/// How a bridge's towers, deck and approaches are built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// Masonry towers with arches, trusses over the road, a promenade, masonry approaches.
    Masonry,
    /// Painted steel towers with portal struts, a truss under the road, viaducts.
    Steel,
}

/// One suspension bridge's dimensions (m), from its stage's parameters.
#[derive(Clone, Debug)]
struct Bridge {
    style: Style,
    /// The steel's paint: the cables, suspenders and trusses (and in the steel style the
    /// towers and the deck's sides).
    paint: [u8; 3],
    /// A steel tower's legs' width across the bridge.
    leg: f32,
    /// A steel tower's portal struts' centres, above the base.
    struts: Vec<f32>,
    /// The suspenders' spacing along the cables.
    suspender_step: f32,
    /// Where a steel bridge's viaduct piers stand (before the shift), if not evenly spaced.
    viaduct_piers: Option<Vec<f32>>,
    /// Where a masonry approach must open for a street under it, `[centre, width]` along the
    /// bridge before the shift; the even arches fill the stretches between.
    street_openings: Vec<[f32; 2]>,
    main: f32,
    sides: [f32; 2],
    /// Each approach's length from the anchorage's river face to the street, anchorage
    /// included.
    approaches: [f32; 2],
    /// The street's height at each end, above the base.
    ends: [f32; 2],
    tower_h: f32,
    /// The tower's size along the bridge and across it, above the roadway.
    tower: Vec2,
    /// Each arch's width and its height from the roadway to the apex.
    arch: Vec2,
    clearance: f32,
    deck_w: f32,
    truss: f32,
    sag: f32,
    /// The anchorage's size along, across and its height (the road crosses its top).
    anchorage: Vec3,
    /// The cables' positions across the deck.
    cables: Vec<f32>,
    stay_reach: f32,
    stays: u32,
    /// The raised paths beside a steel bridge's roadway, if it has them.
    paths: Option<SidePaths>,
    /// Added to every `x` so the model centres on its whole length.
    shift: f32,
}

// Track samples use the very same camber, model shift and approach grades
// as the mesh. Build the bridge just once per railway build.
pub fn rail_profile(params: &SuspensionBridge, seat: &Seat) -> Option<impl Fn(f32) -> f32 + use<>> {
    let bridge = Bridge::from_params(params, seat)?;
    Some(move |x| bridge.road(x - bridge.shift))
}

impl Bridge {
    fn from_params(params: &SuspensionBridge, seat: &Seat) -> Option<Bridge> {
        let main = params.main_span_m;
        let sides = params.side_spans_m;
        let approaches = params.approaches_m;
        let style = match params.style {
            TowerStyle::Masonry => Style::Masonry,
            TowerStyle::Steel => Style::Steel,
        };
        let paint = match params.paint {
            None if style == Style::Masonry => STEEL,
            Some(SuspensionPaint::Tan) => STEEL,
            Some(SuspensionPaint::InternationalOrange) => INTERNATIONAL_ORANGE,
            Some(SuspensionPaint::Grey) => super::arches::BRIDGE_GREY,
            None => return None,
        };
        let [tl, tw] = params.tower_m;
        let [aw, ah] = match style {
            Style::Masonry => params.arch_m?,
            Style::Steel => [1.0, 1.0],
        };
        let (leg, struts) = match style {
            Style::Masonry => (0.0, Vec::new()),
            Style::Steel => (params.leg_m?, params.struts_m.clone()?),
        };
        let [al, ac, aht] = params.anchorage_m;
        let mut b = Bridge {
            style,
            paint,
            leg,
            struts,
            suspender_step: params.suspender_step_m.unwrap_or(SUSPENDER_STEP_M),
            viaduct_piers: params.viaduct_piers_m.clone(),
            street_openings: params.street_openings_m.clone(),
            main,
            sides,
            approaches,
            ends: seat
                .approach_end_m
                .or(params.approach_end_m)
                .unwrap_or([8.0, 8.0]),
            tower_h: params.tower_height_m,
            tower: Vec2::new(tl, tw),
            arch: Vec2::new(aw, ah),
            clearance: params.clearance_m,
            deck_w: params.deck_width_m,
            truss: params.truss_m.unwrap_or(6.0),
            sag: params.cable_sag_m,
            anchorage: Vec3::new(al, ac, aht),
            cables: params.cables_m.clone(),
            stay_reach: params.stay_reach_m,
            stays: params.stays_per_side,
            paths: params.side_paths,
            shift: 0.0,
        };
        let valid = [
            main,
            sides[0],
            sides[1],
            tl,
            tw,
            aw,
            ah,
            al,
            ac,
            aht,
            b.deck_w,
            b.suspender_step,
        ]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
            && approaches.iter().all(|a| *a > al)
            && b.street_openings_fit()
            && b.paths_fit()
            && match style {
                Style::Masonry => {
                    2.0 * aw < tw && b.road_at_tower() + ah < b.tower_h - SADDLE_DROP_M
                }
                Style::Steel => {
                    b.leg > 0.0
                        && 2.0 * b.leg < tw
                        && b.struts.iter().all(|y| {
                            (b.road_at_tower() + STRUT_DEPTH_M..=b.tower_h - STRUT_DEPTH_M / 2.0)
                                .contains(y)
                        })
                }
            };
        if !valid {
            return None;
        }
        let [e0, e1] = b.ends_x();
        b.shift = -(e0 + e1) / 2.0;
        Some(b)
    }

    /// The towers' centres along the bridge, before the shift.
    fn towers_x(&self) -> [f32; 2] {
        [-self.main / 2.0, self.main / 2.0]
    }

    /// The anchorages' river faces.
    fn anchors_x(&self) -> [f32; 2] {
        let [t0, t1] = self.towers_x();
        [t0 - self.sides[0], t1 + self.sides[1]]
    }

    /// The streets at the two ends.
    fn ends_x(&self) -> [f32; 2] {
        let [a0, a1] = self.anchors_x();
        [a0 - self.approaches[0], a1 + self.approaches[1]]
    }

    /// How the cables and girders take the light: the steel style's as its towers do.
    fn steel(&self) -> Finish {
        match self.style {
            Style::Masonry => Finish::Matte,
            Style::Steel => Finish::PaintedSteel,
        }
    }

    /// The deck's depth below the road: a thin deck under trusses that stand over it, or the
    /// whole stiffening truss under the road in the steel style.
    fn deck_depth(&self) -> f32 {
        match self.style {
            Style::Masonry => DECK_DEPTH_M,
            Style::Steel => self.truss,
        }
    }

    fn road_mid(&self) -> f32 {
        self.clearance + self.deck_depth()
    }

    fn road_at_tower(&self) -> f32 {
        self.road_mid() - CAMBER_M
    }

    /// The road's surface (m above the base) at `x` (before the shift).
    fn road(&self, x: f32) -> f32 {
        let [t0, t1] = self.towers_x();
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let rt = self.road_at_tower();
        let ra = self.anchorage.z;
        let al = self.anchorage.x;
        if (t0..=t1).contains(&x) {
            let u = 2.0 * x / self.main;
            rt + (self.road_mid() - rt) * (1.0 - u * u)
        } else if (a0..t0).contains(&x) {
            ra + (rt - ra) * (x - a0) / self.sides[0]
        } else if x > t1 && x <= a1 {
            rt + (ra - rt) * (x - t1) / self.sides[1]
        } else if x < a0 - al {
            self.ends[0] + (ra - self.ends[0]) * (x - e0) / (a0 - al - e0)
        } else if x > a1 + al {
            self.ends[1] + (ra - self.ends[1]) * (e1 - x) / (e1 - a1 - al)
        } else {
            ra
        }
    }

    /// How high (m) the trusses stand above the road at `x`: full over the spans, fading into
    /// the anchorages, and kept under the cables where they come down to meet the deck.
    fn truss_at(&self, x: f32) -> f32 {
        if self.style == Style::Steel {
            return 0.0;
        }
        let [a0, a1] = self.anchors_x();
        let reach = (x - a0).min(a1 - x);
        if reach <= 0.0 {
            return 0.0;
        }
        let full = self.truss * (reach / TRUSS_FADE_M).min(1.0);
        match self.cable(x) {
            Some(y) => full.min((y - CABLE_OVER_TRUSS_M - self.road(x)).max(0.0)),
            None => full,
        }
    }

    fn saddle_y(&self) -> f32 {
        self.tower_h - SADDLE_DROP_M
    }

    /// The cable's height at `x` over the spans (before the shift), if it hangs there.
    fn cable(&self, x: f32) -> Option<f32> {
        let [t0, t1] = self.towers_x();
        let [a0, a1] = self.anchors_x();
        let top = self.saddle_y();
        let entry = self.anchorage.z + ANCHOR_ENTRY_M.y;
        if (t0..=t1).contains(&x) {
            let u = 2.0 * x / self.main;
            return Some(top - self.sag * (1.0 - u * u));
        }
        // The side spans carry the same tension per unit weight, so their sag goes as the
        // square of their length.
        let side = |u: f32, len: f32| {
            let sag = self.sag * (len / self.main).powi(2);
            top + (entry - top) * u - 4.0 * sag * u * (1.0 - u)
        };
        let (e0, e1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
        if (e0..t0).contains(&x) {
            Some(side((t0 - x) / (t0 - e0), t0 - e0))
        } else if x > t1 && x <= e1 {
            Some(side((x - t1) / (e1 - t1), e1 - t1))
        } else {
            None
        }
    }

    /// Where the suspenders hang, before the shift: at even steps from anchorage to anchorage, but
    /// not in a tower or where the side paths turn out round one.
    fn suspender_xs(&self) -> Vec<f32> {
        let [a0, a1] = self.anchors_x();
        let turn = self.pass().map_or(0.0, |p| p.far);
        let clear = |x: &f32| self.towers_x().iter().all(|t| (x - t).abs() > turn);
        let entry = ANCHOR_ENTRY_M.x;
        samples(a0 + entry, a1 - entry, self.suspender_step)
            .into_iter()
            .filter(|x| !self.in_tower(*x, 0.5) && clear(x))
            .collect()
    }

    /// Whether `x` passes through a tower.
    fn in_tower(&self, x: f32, margin: f32) -> bool {
        self.towers_x()
            .iter()
            .any(|t| (x - t).abs() < self.tower.x / 2.0 + margin)
    }

    /// The arches' centres across the tower, and the piers' width.
    fn arches_z(&self) -> ([f32; 2], f32) {
        let pier = (self.tower.y - 2.0 * self.arch.x) / 3.0;
        let c = pier / 2.0 + self.arch.x / 2.0;
        ([-c, c], pier)
    }
}

/// Samples from `a` to `b` at most `step` apart, both ends included.
pub(super) fn samples(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// Samples along a stretch at most `step` apart, with every one of `bends` that lies inside it.
pub(super) fn samples_through([from, to]: [f32; 2], bends: &[f32], step: f32) -> Vec<f32> {
    let mut ends = vec![from];
    ends.extend(bends.iter().copied().filter(|x| *x > from && *x < to));
    ends.push(to);
    let mut xs = vec![from];
    for w in ends.windows(2) {
        xs.extend_from_slice(&samples(w[0], w[1], step)[1..]);
    }
    xs
}

/// A ribbon along `xs` between `top(x)` and `bottom(x)`, `half` either side of `z0` across:
/// its top, underside, sides and end caps.
pub(super) fn ribbon(
    b: &mut Builder,
    xs: &[f32],
    z0: f32,
    half: f32,
    top: impl Fn(f32) -> f32,
    bottom: impl Fn(f32) -> f32,
) {
    let (zl, zr) = (z0 - half, z0 + half);
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (t0, t1, b0, b1) = (top(x0), top(x1), bottom(x0), bottom(x1));
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        face(
            b,
            &[p(x0, t0, zl), p(x1, t1, zl), p(x1, t1, zr), p(x0, t0, zr)],
            Vec3::Y,
        );
        face(
            b,
            &[p(x0, b0, zl), p(x1, b1, zl), p(x1, b1, zr), p(x0, b0, zr)],
            Vec3::NEG_Y,
        );
        face(
            b,
            &[p(x0, b0, zl), p(x1, b1, zl), p(x1, t1, zl), p(x0, t0, zl)],
            Vec3::NEG_Z,
        );
        face(
            b,
            &[p(x0, b0, zr), p(x1, b1, zr), p(x1, t1, zr), p(x0, t0, zr)],
            Vec3::Z,
        );
    }
    if let (Some(&first), Some(&last)) = (xs.first(), xs.last()) {
        for (x, out) in [(first, Vec3::NEG_X), (last, Vec3::X)] {
            let (t, bo) = (top(x), bottom(x));
            face(
                b,
                &[
                    Vec3::new(x, bo, zl),
                    Vec3::new(x, bo, zr),
                    Vec3::new(x, t, zr),
                    Vec3::new(x, t, zl),
                ],
                out,
            );
        }
    }
}

/// A suspension bridge: `main_span_m`, `side_spans_m` `[first, second]`, `approaches_m` (from
/// each anchorage's river face to the street), `approach_end_m` (the streets' heights above the
/// base; the shell sets them from the drawn ground), `tower_height_m`, `tower_m` `[along,
/// across]`, `arch_m` `[width, height from the road]`, `clearance_m` (to the deck's underside
/// mid-span), `deck_width_m`, `truss_m`, `cable_sag_m`, `anchorage_m` `[along, across,
/// height]`, `cables_m` (positions across), `stay_reach_m`, `stays_per_side` and
/// `suspender_step_m`. `style` is `masonry` (the default) or `steel`; a steel bridge takes
/// `leg_m` (each leg's width across) and `struts_m` (the portal struts' heights) in place of
/// `arch_m`, `paint` (`international_orange`, `tan` or `grey`) and optionally `viaduct_piers_m` (where
/// the approach viaducts' piers stand, metres from mid-span; evenly spaced without it).
/// A masonry bridge may take `street_openings_m` (`[centre, width]` of each arch that must stand
/// over a street, metres from mid-span; the even arches fill the rest of the approach).
pub fn suspension_bridge(params: &SuspensionBridge, seat: &Seat, lod: Lod) -> Option<Model> {
    let br = Bridge::from_params(params, seat)?;
    let mut m = Model::default();
    towers(&mut m, &br, lod);
    anchorages_and_approaches(&mut m, &br, lod);
    deck(&mut m, &br, lod);
    promenade::build(&mut m, &br, lod);
    side_paths::build(&mut m, &br, lod);
    cables(&mut m, &br, lod);
    colliders(&mut m, &br);
    promenade::colliders(&mut m, &br);
    side_paths::colliders(&mut m, &br);
    Some(m)
}

fn towers(m: &mut Model, br: &Bridge, lod: Lod) {
    if br.style == Style::Steel {
        steel_towers(m, br);
        return;
    }
    let rt = br.road_at_tower();
    let apex = rt + br.arch.y;
    let spring = apex - ARCH_HEAD_SHARE * br.arch.x;
    let over = apex + 1.0;
    let (h, s) = (br.tower_h, br.shift);
    let half = br.tower / 2.0;
    let ([c0, c1], pier) = br.arches_z();
    let piers = [
        (-half.y, -half.y + pier),
        (-pier / 2.0, pier / 2.0),
        (half.y - pier, half.y),
    ];
    for t in br.towers_x() {
        let x = t + s;
        let (x0, x1) = (x - half.x, x + half.x);
        let b = m.part(MASONRY);
        // The footing, battered out a little below the road.
        block(
            b,
            Vec3::new(x0 - 0.75, -FOOTING_M, -half.y - 0.75),
            Vec3::new(x1 + 0.75, rt - 0.5, half.y + 0.75),
        );
        if lod == Lod::Far {
            block(
                b,
                Vec3::new(x0, rt - 0.5, -half.y),
                Vec3::new(x1, h, half.y),
            );
            let shade = m.part(MASONRY_SHADOW);
            for c in [c0, c1] {
                for (fx, out) in [(x0 - 0.05, -1.0), (x1 + 0.05, 1.0)] {
                    let hw = br.arch.x / 2.0;
                    face(
                        shade,
                        &[
                            Vec3::new(fx, rt, c - hw),
                            Vec3::new(fx, rt, c + hw),
                            Vec3::new(fx, spring, c + hw),
                            Vec3::new(fx, apex, c),
                            Vec3::new(fx, spring, c - hw),
                        ],
                        Vec3::new(out, 0.0, 0.0),
                    );
                }
            }
            continue;
        }
        // The three piers between and beside the arches, up to the arches' heads.
        for (z0, z1) in piers {
            block(b, Vec3::new(x0, rt - 0.5, z0), Vec3::new(x1, over, z1));
        }
        // The pointed heads over each arch: equilateral, each side an arc centred on the
        // other side's springing point, in a few straight pieces.
        for c in [c0, c1] {
            let w = br.arch.x;
            for side in [-1.0f32, 1.0] {
                let centre = c - side * w / 2.0;
                let arc: Vec<Vec2> = (0..=ARCH_PIECES)
                    .map(|k| {
                        let a = std::f32::consts::FRAC_PI_3 * k as f32 / ARCH_PIECES as f32;
                        Vec2::new(centre + side * w * a.cos(), spring + w * a.sin())
                    })
                    .collect();
                for seg in arc.windows(2) {
                    slab(
                        b,
                        x0,
                        x1,
                        &[
                            seg[0],
                            seg[1],
                            Vec2::new(seg[1].x, over),
                            Vec2::new(seg[0].x, over),
                        ],
                    );
                }
            }
        }
        // The wall over the arches, the cornice and the cap.
        block(
            b,
            Vec3::new(x0, over, -half.y),
            Vec3::new(x1, h - 2.5, half.y),
        );
        block(
            b,
            Vec3::new(x0 - 0.6, h - 2.5, -half.y - 0.6),
            Vec3::new(x1 + 0.6, h - 1.2, half.y + 0.6),
        );
        block(
            b,
            Vec3::new(x0 + 0.3, h - 1.2, -half.y + 0.3),
            Vec3::new(x1 - 0.3, h, half.y - 0.3),
        );
    }
}

/// A steel tower's pieces as boxes `(lo, hi)`: each leg in stages narrowing along the bridge,
/// and the portal struts between the legs (one under the deck, the rest over the road).
fn steel_tower_boxes(br: &Bridge, x: f32) -> Vec<(Vec3, Vec3)> {
    let (h, half) = (br.tower_h, br.tower / 2.0);
    let zs = [-half.y + br.leg / 2.0, half.y - br.leg / 2.0];
    let mut out = Vec::new();
    for z in zs {
        for k in 0..LEG_STAGES {
            let (u0, u1) = (
                k as f32 / LEG_STAGES as f32,
                (k + 1) as f32 / LEG_STAGES as f32,
            );
            let along = half.x * (1.0 - (1.0 - LEG_TOP_SHARE) * u0);
            let (y0, y1) = (
                PIER_TOP_M + (h - PIER_TOP_M) * u0,
                PIER_TOP_M + (h - PIER_TOP_M) * u1,
            );
            out.push((
                Vec3::new(x - along, y0, z - br.leg / 2.0),
                Vec3::new(x + along, y1, z + br.leg / 2.0),
            ));
        }
    }
    let inner = half.y - br.leg;
    let under = br.road_at_tower() - br.deck_depth() - STRUT_DEPTH_M;
    for y in std::iter::once(under).chain(br.struts.iter().copied()) {
        let u = ((y - PIER_TOP_M) / (h - PIER_TOP_M)).clamp(0.0, 1.0);
        let along = STRUT_SHARE * half.x * (1.0 - (1.0 - LEG_TOP_SHARE) * u);
        out.push((
            Vec3::new(x - along, y - STRUT_DEPTH_M / 2.0, -inner),
            Vec3::new(x + along, y + STRUT_DEPTH_M / 2.0, inner),
        ));
    }
    out
}

/// The steel style's towers: concrete piers, painted legs and struts, a cap over each leg.
fn steel_towers(m: &mut Model, br: &Bridge) {
    let half = br.tower / 2.0;
    for t in br.towers_x() {
        let x = t + br.shift;
        block(
            m.finished_part(Finish::Plaster, CONCRETE),
            Vec3::new(x - half.x - 2.0, -FOOTING_M, -half.y - 2.0),
            Vec3::new(x + half.x + 2.0, PIER_TOP_M, half.y + 2.0),
        );
        let b = m.finished_part(br.steel(), br.paint);
        for (lo, hi) in steel_tower_boxes(br, x) {
            block(b, lo, hi);
        }
    }
}

/// One bay of a masonry approach, before the shift: its two sides and the opening between its
/// piers, or none where the road is too near the street for one.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bay {
    sides: [f32; 2],
    open: Option<Opening>,
}

/// An arch under a masonry approach: its two edges, where its curve starts and its crown's
/// height.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Opening {
    edges: [f32; 2],
    spring: f32,
    crown: f32,
}

impl Opening {
    /// The arch's underside at `x`.
    fn underside(&self, x: f32) -> f32 {
        let [a, b] = self.edges;
        let t = ((x - (a + b) * 0.5) / ((b - a) * 0.5).max(0.1)).clamp(-1.0, 1.0);
        self.spring + (self.crown - self.spring) * (1.0 - t * t).sqrt()
    }

    /// The ends of the straight pieces the arch is drawn and bounced off in.
    fn pieces(&self) -> [f32; APPROACH_ARCH_PIECES + 1] {
        let [a, b] = self.edges;
        std::array::from_fn(|i| a + (b - a) * i as f32 / APPROACH_ARCH_PIECES as f32)
    }
}

impl Bridge {
    /// The two approaches' stretches of masonry, each from its street end to its anchorage's
    /// landward face, with the street's height there.
    fn approach_runs(&self) -> [(f32, f32, f32); 2] {
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let al = self.anchorage.x;
        [(e0, a0 - al, self.ends[0]), (e1, a1 + al, self.ends[1])]
    }

    /// Whether every street's opening lies on one approach with a pier's width of masonry
    /// each side of it.
    fn street_openings_fit(&self) -> bool {
        let mut edges: Vec<[f32; 2]> = self
            .street_openings
            .iter()
            .map(|[c, w]| [c - w / 2.0, c + w / 2.0])
            .collect();
        edges.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let on_a_run = |[a, b]: [f32; 2]| {
            self.approach_runs().iter().any(|(end, near, _)| {
                a < b && a - end.min(*near) >= PIER_M[0] && end.max(*near) - b >= PIER_M[0]
            })
        };
        edges.iter().all(|&e| on_a_run(e))
            && edges.windows(2).all(|w| w[1][0] - w[0][1] >= PIER_M[0])
    }

    /// The bays of the approach from the street at `end` to the anchorage at `near`, in that
    /// order. The streets' openings stand where the streets run, and even arches about
    /// [`BAY_M`] apart fill the rest.
    fn approach_bays(&self, end: f32, near: f32, street: f32) -> Vec<Bay> {
        let dir = (near - end).signum();
        let length = (near - end).abs();
        // Everything here is measured from the street end towards the anchorage.
        let mut streets: Vec<[f32; 2]> = self
            .street_openings
            .iter()
            .map(|[c, w]| {
                let c = (c - end) * dir;
                [c - w / 2.0, c + w / 2.0]
            })
            .filter(|[a, b]| *a > 0.0 && *b < length)
            .collect();
        streets.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let openings = if streets.is_empty() {
            let n = (length / BAY_M).floor().max(1.0) as usize;
            let bay = length / n as f32;
            let pier = pier_width(bay);
            (0..n)
                .map(|k| [k as f32 * bay + pier, (k + 1) as f32 * bay - pier])
                .collect()
        } else {
            let mut all = Vec::new();
            let mut from = 0.0;
            for next in streets
                .iter()
                .copied()
                .map(Some)
                .chain(std::iter::once(None))
            {
                let to = next.map_or(length, |s| s[0]);
                all.extend(even_openings(from, to));
                if let Some(s) = next {
                    all.push(s);
                    from = s[1];
                }
            }
            all
        };
        // Neighbouring bays meet in the middle of the masonry between their openings.
        let joint = |k: usize| match (k.checked_sub(1).map(|i| openings[i]), openings.get(k)) {
            (Some(before), Some(after)) => (before[1] + after[0]) * 0.5,
            (None, _) => 0.0,
            (_, None) => length,
        };
        (0..openings.len())
            .map(|k| {
                let at = |d: f32| end + dir * d;
                let order = |a: f32, b: f32| [at(a).min(at(b)), at(a).max(at(b))];
                let [a, b] = openings[k];
                let (from, to) = (joint(k), joint(k + 1));
                let mid = (a + b) * 0.5;
                let ground = street + (2.0 - street) * mid / length;
                let crown = self.road(at(mid)) - CROWN_BELOW_ROAD_M;
                Bay {
                    sides: order(from, to),
                    open: (crown - ground >= LOWEST_ARCH_M).then(|| Opening {
                        edges: order(a, b),
                        spring: (crown - (b - a) * 0.5 * 0.65).max(ground + 2.0),
                        crown,
                    }),
                }
            })
            .collect()
    }
}

/// The width (m) of a pier at each side of an even bay `bay` long.
fn pier_width(bay: f32) -> f32 {
    (bay * 0.22).clamp(PIER_M[0], PIER_M[1])
}

/// The even arches' openings between `from` and `to`, two streets' openings: as many as fit
/// with a full pier between each two, or none where the stretch is one pier's masonry.
fn even_openings(from: f32, to: f32) -> Vec<[f32; 2]> {
    let pier = 2.0 * pier_width(BAY_M);
    let n = ((to - from - pier) / BAY_M).floor().max(0.0) as usize;
    let bay = (to - from - pier) / n.max(1) as f32;
    (0..n)
        .map(|k| {
            let b = from + (k + 1) as f32 * bay;
            [b - bay + pier, b]
        })
        .collect()
}

/// Builds one pierced bay of a masonry approach, leaving a real arch opening so street views
/// see through the approach vaults instead of dark painted quads.
fn approach_bay(m: &mut Model, br: &Bridge, bay: &Bay, open: &Opening, stone: [u8; 3]) {
    let (s, hw) = (br.shift, br.deck_w / 2.0);
    let b = m.part([
        MASONRY[0].saturating_sub(14),
        MASONRY[1].saturating_sub(14),
        MASONRY[2].saturating_sub(12),
    ]);
    let ([x0, x1], [a, z]) = (bay.sides, open.edges);
    // The piers' tops slope with the road: level ones stood up out of it as steps.
    for (lo, hi) in [(x0, a), (z, x1)] {
        ribbon(
            b,
            &[lo + s, hi + s],
            0.0,
            hw,
            |x| br.road(x - s),
            |_| -FOOTING_M,
        );
    }
    let wall = m.part(stone);
    for w in open.pieces().windows(2) {
        let sx = [w[0] + s, w[1] + s];
        ribbon(
            wall,
            &sx,
            0.0,
            hw,
            |x| br.road(x - s),
            |x| open.underside(x - s),
        );
    }
}

fn anchorages_and_approaches(m: &mut Model, br: &Bridge, lod: Lod) {
    if br.style == Style::Steel {
        steel_anchorages_and_viaducts(m, br);
        return;
    }
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    let a = br.anchorage;
    let hw = br.deck_w / 2.0;
    let b = m.part(MASONRY);
    for (inner, dir) in [(a0, -1.0f32), (a1, 1.0)] {
        let outer = inner + dir * a.x;
        let (lo, hi) = (inner.min(outer) + s, inner.max(outer) + s);
        block(
            b,
            Vec3::new(lo, -FOOTING_M, -a.y / 2.0),
            Vec3::new(hi, a.z, a.y / 2.0),
        );
    }
    if lod == Lod::Far {
        let b = m.part(MASONRY);
        for (from, to) in [(e0, a0 - a.x), (a1 + a.x, e1)] {
            let xs = samples(from, to, SEGMENT_M);
            let shifted: Vec<f32> = xs.iter().map(|x| x + s).collect();
            ribbon(b, &shifted, 0.0, hw, |x| br.road(x - s), |_| -FOOTING_M);
        }
        return;
    }
    for (end, near, street) in br.approach_runs() {
        for (k, bay) in br.approach_bays(end, near, street).iter().enumerate() {
            let Some(open) = &bay.open else {
                let xs: Vec<f32> = samples(bay.sides[0], bay.sides[1], SEGMENT_M)
                    .into_iter()
                    .map(|x| x + s)
                    .collect();
                ribbon(
                    m.part(MASONRY),
                    &xs,
                    0.0,
                    hw,
                    |x| br.road(x - s),
                    |_| -FOOTING_M,
                );
                continue;
            };
            let stone = if k % 2 == 0 {
                MASONRY
            } else {
                [
                    MASONRY[0].saturating_add(6),
                    MASONRY[1].saturating_add(4),
                    MASONRY[2].saturating_add(2),
                ]
            };
            approach_bay(m, br, bay, open, stone);
        }
    }
}

/// The concrete piers under the steel style's approach viaducts, as boxes `(lo, hi)`.
fn viaduct_piers(br: &Bridge) -> Vec<(Vec3, Vec3)> {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    let (al, hw) = (br.anchorage.x, br.deck_w / 2.0);
    let mut out = Vec::new();
    for (from, to) in [(e0, a0 - al), (a1 + al, e1)] {
        let xs = match &br.viaduct_piers {
            Some(given) => given
                .iter()
                .copied()
                .filter(|x| (from.min(to)..=from.max(to)).contains(x))
                .collect(),
            None => samples(from, to, VIADUCT_PIER_STEP_M),
        };
        for x in xs {
            let top = br.road(x) - br.deck_depth();
            // None at the street or the anchorage, nor where the road is near the ground.
            if (x - from).abs() > 1.0 && (x - to).abs() > 1.0 && top > 1.0 {
                out.push((
                    Vec3::new(x + s - 2.0, -FOOTING_M, -hw + 1.0),
                    Vec3::new(x + s + 2.0, top, hw - 1.0),
                ));
            }
        }
    }
    out
}

/// The steel style's concrete anchorages, and approach viaducts: a painted deck as deep as the
/// truss on concrete piers down to their footings.
fn steel_anchorages_and_viaducts(m: &mut Model, br: &Bridge) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    let a = br.anchorage;
    let hw = br.deck_w / 2.0;
    let concrete = m.finished_part(Finish::Plaster, CONCRETE);
    for (inner, dir) in [(a0, -1.0f32), (a1, 1.0)] {
        let outer = inner + dir * a.x;
        block(
            concrete,
            Vec3::new(inner.min(outer) + s, -FOOTING_M, -a.y / 2.0),
            Vec3::new(inner.max(outer) + s, a.z, a.y / 2.0),
        );
    }
    for (lo, hi) in viaduct_piers(br) {
        block(concrete, lo, hi);
    }
    let depth = br.deck_depth();
    let runs = [(e0, a0 - a.x), (a1 + a.x, e1)];
    let paint = m.finished_part(br.steel(), br.paint);
    for (from, to) in runs {
        let xs: Vec<f32> = samples(from, to, SEGMENT_M).iter().map(|x| x + s).collect();
        ribbon(
            paint,
            &xs,
            0.0,
            hw,
            |x| br.road(x - s),
            |x| br.road(x - s) - depth,
        );
    }
}

/// The roadways' surface along `xs` (before the shift), just over what carries it.
fn pave(m: &mut Model, br: &Bridge, xs: &[f32]) {
    // As wide as the deck, or up to the paths' kerbs.
    let half = br
        .path_edges()
        .map_or(br.deck_w / 2.0 - 0.4, |[kerb, _]| kerb);
    let at = |x: f32, z: f32| Vec3::new(x + br.shift, br.road(x) + 0.02, z);
    let r = m.finished_part(Finish::Asphalt, ROAD);
    for w in xs.windows(2) {
        face(
            r,
            &[
                at(w[0], -half),
                at(w[1], -half),
                at(w[1], half),
                at(w[0], half),
            ],
            Vec3::Y,
        );
    }
}

fn deck(m: &mut Model, br: &Bridge, lod: Lod) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let hw = br.deck_w / 2.0;
    let xs = samples(a0, a1, SEGMENT_M);
    let shifted: Vec<f32> = xs.iter().map(|x| x + s).collect();
    let road = |x: f32| br.road(x - s);
    // The road's surface over a deck whose sides and underside show the steel's shade.
    let side = match br.style {
        Style::Masonry => DECK,
        Style::Steel => br.paint,
    };
    let depth = br.deck_depth();
    ribbon(
        m.finished_part(br.steel(), side),
        &shifted,
        0.0,
        hw,
        road,
        |x| road(x) - depth,
    );
    pave(m, br, &xs);
    // The road runs on over the anchorages and down the approaches.
    let ([e0, e1], al) = (br.ends_x(), br.anchorage.x);
    for [end, outer, inner] in [[e0, a0 - al, a0], [e1, a1 + al, a1]] {
        pave(m, br, &[end.min(outer), end.max(outer)]);
        pave(m, br, &[outer.min(inner), outer.max(inner)]);
    }
    if lod == Lod::Far || br.style == Style::Steel {
        return;
    }
    // The trusses on each cable's line: a top chord, and at full detail the diagonals.
    let steel = m.part(br.paint);
    let chord = |x: f32| road(x) + br.truss_at(x - s);
    for &z in &br.cables {
        for w in shifted.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            if br.truss_at(x0 - s).min(br.truss_at(x1 - s)) <= 0.0 {
                continue;
            }
            let r = if lod == Lod::Full { 0.18 } else { 0.35 };
            wire(
                steel,
                Vec3::new(x0, chord(x0), z),
                Vec3::new(x1, chord(x1), z),
                r,
            );
        }
        if lod != Lod::Full {
            continue;
        }
        let xs = samples(a0, a1, SUSPENDER_STEP_M);
        for (i, w) in xs.windows(2).enumerate() {
            let (x0, x1) = (w[0] + s, w[1] + s);
            if br.truss_at(w[0]).min(br.truss_at(w[1])) <= 0.0 {
                continue;
            }
            let (lo, hi) = if i % 2 == 0 { (x0, x1) } else { (x1, x0) };
            // Under a tower's balcony they stop at its boards, which they carry.
            let top = br
                .balcony_underside(w[0], w[1], z)
                .map_or(chord(hi), |under| under.min(chord(hi)));
            wire(
                steel,
                Vec3::new(lo, road(lo) - DECK_DEPTH_M, z),
                Vec3::new(hi, top, z),
                0.08,
            );
        }
    }
}

fn cables(m: &mut Model, br: &Bridge, lod: Lod) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [t0, t1] = br.towers_x();
    let (e0, e1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
    let radius = match lod {
        Lod::Full => 0.25,
        Lod::Mid => 0.5,
        Lod::Far => 1.2,
    };
    let steel = m.finished_part(br.steel(), br.paint);
    let spans = [(e0, t0), (t0, t1), (t1, e1)];
    let planes: Vec<f32> = if lod == Lod::Far {
        // From far off the four cables read as the outer two.
        let lo = br.cables.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = br.cables.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        vec![lo, hi]
    } else {
        br.cables.clone()
    };
    for &z in &planes {
        for (from, to) in spans {
            let xs = samples(from, to, SEGMENT_M);
            for w in xs.windows(2) {
                let (Some(y0), Some(y1)) = (br.cable(w[0]), br.cable(w[1])) else {
                    continue;
                };
                wire(
                    steel,
                    Vec3::new(w[0] + s, y0, z),
                    Vec3::new(w[1] + s, y1, z),
                    radius,
                );
            }
        }
    }
    if lod != Lod::Full {
        return;
    }
    // The suspenders, from each cable down to its truss.
    for &z in &br.cables {
        for x in br.suspender_xs() {
            let Some(top) = br.cable(x) else { continue };
            let foot = br.road(x) + br.truss_at(x);
            if top - foot > 1.0 {
                wire(
                    steel,
                    Vec3::new(x + s, top, z),
                    Vec3::new(x + s, foot, z),
                    0.07,
                );
            }
        }
    }
    // The diagonal stays, fanning from just under each saddle down to the trusses.
    if br.stays == 0 || br.stay_reach <= 0.0 {
        return;
    }
    let from_y = br.saddle_y() - 2.0;
    for t in [t0, t1] {
        for dir in [-1.0f32, 1.0] {
            for k in 1..=br.stays {
                let x = t + dir * (br.tower.x / 2.0 + br.stay_reach * k as f32 / br.stays as f32);
                if !(a0..=a1).contains(&x) {
                    continue;
                }
                let foot = br.road(x) + br.truss_at(x);
                for &z in &br.cables {
                    wire(
                        steel,
                        Vec3::new(t + s + dir * br.tower.x / 2.0, from_y, z),
                        Vec3::new(x + s, foot, z),
                        0.08,
                    );
                }
            }
        }
    }
}

/// The towers (footing, piers, the wall over the arches), the anchorages, the deck and the
/// approaches in pieces following the road, and each cable in pieces that rise little.
fn colliders(m: &mut Model, br: &Bridge) {
    let s = br.shift;
    let rt = br.road_at_tower();
    let over = rt + br.arch.y + 1.0;
    let h = br.tower_h;
    let half = br.tower / 2.0;
    let (_, pier) = br.arches_z();
    let add = |m: &mut Model, lo: Vec3, hi: Vec3| m.collide((lo + hi) / 2.0, hi - lo);
    for t in br
        .towers_x()
        .into_iter()
        .filter(|_| br.style == Style::Steel)
    {
        let x = t + s;
        add(
            m,
            Vec3::new(x - half.x - 2.0, -FOOTING_M, -half.y - 2.0),
            Vec3::new(x + half.x + 2.0, PIER_TOP_M, half.y + 2.0),
        );
        for (lo, hi) in steel_tower_boxes(br, x) {
            add(m, lo, hi);
        }
    }
    if br.style == Style::Steel {
        for (lo, hi) in viaduct_piers(br) {
            add(m, lo, hi);
        }
    }
    for t in br
        .towers_x()
        .into_iter()
        .filter(|_| br.style == Style::Masonry)
    {
        let x = t + s;
        add(
            m,
            Vec3::new(x - half.x, -FOOTING_M, -half.y),
            Vec3::new(x + half.x, rt - 0.5, half.y),
        );
        for z in [-half.y + pier / 2.0, 0.0, half.y - pier / 2.0] {
            add(
                m,
                Vec3::new(x - half.x, rt - 0.5, z - pier / 2.0),
                Vec3::new(x + half.x, over, z + pier / 2.0),
            );
        }
        add(
            m,
            Vec3::new(x - half.x, over, -half.y),
            Vec3::new(x + half.x, h, half.y),
        );
    }
    let a = br.anchorage;
    let [a0, a1] = br.anchors_x();
    for (inner, dir) in [(a0, -1.0f32), (a1, 1.0)] {
        let outer = inner + dir * a.x;
        add(
            m,
            Vec3::new(inner.min(outer) + s, -FOOTING_M, -a.y / 2.0),
            Vec3::new(inner.max(outer) + s, a.z, a.y / 2.0),
        );
    }
    let [e0, e1] = br.ends_x();
    let hw = br.deck_w / 2.0;
    // A masonry approach's arches stand open: the fly passes under them.
    let arches: Vec<Opening> = if br.style == Style::Masonry {
        br.approach_runs()
            .iter()
            .flat_map(|&(end, near, street)| br.approach_bays(end, near, street))
            .filter_map(|bay| bay.open)
            .collect()
    } else {
        Vec::new()
    };
    // The deck over the spans (road and underside) and the approaches down to their footings.
    for (from, to, solid) in [(e0, a0 - a.x, true), (a0, a1, false), (a1 + a.x, e1, true)] {
        let piece = match br.style {
            Style::Masonry => DECK_COLLIDER_M,
            Style::Steel => {
                let slope = (br.road(to) - br.road(from)).abs() / (to - from);
                STEEL_DECK_COLLIDER_M.min(STEEL_DECK_COLLIDER_RISE_M / slope.max(1e-3))
            }
        };
        let mut xs = samples(from, to, piece);
        if solid {
            xs.extend(
                arches
                    .iter()
                    .flat_map(Opening::pieces)
                    .filter(|x| (from..=to).contains(x)),
            );
            xs.sort_by(f32::total_cmp);
            xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        }
        for w in xs.windows(2) {
            let (r0, r1) = (br.road(w[0]), br.road(w[1]));
            let top = r0.max(r1);
            let mid = (w[0] + w[1]) * 0.5;
            let arch = arches
                .iter()
                .find(|o| (o.edges[0]..=o.edges[1]).contains(&mid));
            let bottom = match arch {
                Some(o) => o.underside(w[0]).min(o.underside(w[1])),
                None if solid && br.style == Style::Masonry => -FOOTING_M,
                None => r0.min(r1) - br.deck_depth(),
            };
            add(
                m,
                Vec3::new(w[0] + s, bottom, -hw),
                Vec3::new(w[1] + s, top, hw),
            );
        }
    }
    // The cables: each piece rises little, so its box hugs the cable.
    let rise = CABLE_COLLIDER_RISE_M.max(CABLE_COLLIDER_RISE_SHARE * br.sag);
    // Each cable has its own boxes: the fly passes between two that hang side by side.
    let [t0, t1] = br.towers_x();
    let (c0, c1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
    for (from, to) in [(c0, t0), (t0, t1), (t1, c1)] {
        let mut x = from;
        while x < to - 1e-3 {
            let y0 = br.cable(x).unwrap_or(0.0);
            let mut step = SEGMENT_M * 4.0;
            while step > 0.5 && (br.cable((x + step).min(to)).unwrap_or(y0) - y0).abs() > rise {
                step /= 2.0;
            }
            let next = (x + step).min(to);
            let y1 = br.cable(next).unwrap_or(y0);
            for z in &br.cables {
                add(
                    m,
                    Vec3::new(x + s, y0.min(y1) - 0.3, z - 0.3),
                    Vec3::new(next + s, y0.max(y1) + 0.3, z + 0.3),
                );
            }
            x = next;
        }
    }
}

#[cfg(test)]
#[path = "bridges_tests.rs"]
mod tests;
