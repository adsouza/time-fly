//! Bicycle racks along the kerb and the bicycles in them
//! ([`timefly_core::settlement::city::bike_racks`] has the rules).
//!
//! [`place`] and [`place_on_block`] stand the racks once the lamps, poles, signals and stops have
//! their places, and [`clear`] takes those away that the tile's buildings and railways leave no room
//! for. A rack and its bicycles come in [`VARIANTS`] arrangements a kind ([`RackKind`]), so the
//! shell draws every rack in view from a few shared meshes with one material. They are small and
//! thin: it draws them only within [`SEEN_M`].
//!
//! In a rack's own frame the kerb runs along x, the walls are on the +z side, and the origin is on
//! the pavement at the rack's middle.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use std::sync::Arc;

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::bike_racks::{
    Bike, Cycling, KERB_GAP_M, Lay, Rack, TRY_EVERY_M, bike_in, filled, rack_chance, rack_in,
};
use timefly_core::settlement::city::street_detail::sidewalk_m;
use timefly_core::works::RailClearance;
use timefly_geom::Builder;

use super::bicycles::{
    BLACK_SEAT, BLACK_STEEL, BOX_WOOD, CHROME, LEATHER, OLD_PAINT, PAINT, Parts, TYRE, WICKER,
    bicycle, circle, tube,
};
use super::generic::{CrossingSpot, GenericSpec, clear_of, hash_at, on_any_road};
use crate::street_signs::canopies::Canopy;
use crate::street_signs::seat::stands;
use crate::survey::Survey;

use super::{CANAL_CLEAR_M, CYCLE_TRACK_M, Cycle, Ground, KERB_M, Piece, Street, v3};

/// How near (m) the camera must be to a rack for it to be drawn.
pub const SEEN_M: f32 = 130.0;
/// How many arrangements of bicycles each kind of rack comes in.
pub const VARIANTS: u8 = 6;

/// How far (m) a rack's end keeps from a lamp, a pole or the like, from a bus stop's middle, from a
/// crossing's middle and from a street's corner.
const POST_CLEAR_M: f64 = 1.0;
const STOP_CLEAR_M: f64 = 4.0;
const CROSSING_CLEAR_M: f64 = 4.0;
const CORNER_CLEAR_M: f64 = 6.0;
/// How far (m) a rack keeps from the middle of a track in the street, and of one beside it, whose
/// bank spreads that far.
const TRAM_M: f64 = 1.7;
const BANK_M: f64 = 6.0;
/// The steepest street (rise over run) racks stand on.
const STEEPEST: f32 = 0.08;

const SALT_RACK: u32 = 0xB1CE_0001;
const SALT_DESIGN: u32 = 0xB1CE_0002;
const SALT_VARIANT: u32 = 0xB1CE_0003;

/// All that decides a rack's mesh: racks alike in it share one.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct RackKind {
    pub rack: Rack,
    pub lay: Lay,
    pub cycling: Cycling,
    /// The calendar year (CE), which its bicycles are of.
    pub year: i16,
    /// Which arrangement, below [`VARIANTS`].
    pub variant: u8,
}

impl RackKind {
    /// How many places it has: hoops, posts or slots along it.
    fn places(self) -> usize {
        let more = usize::from(self.variant % 3);
        match (self.rack, self.lay) {
            (Rack::WheelSlots, _) => 5 + more,
            (Rack::Wave, _) => 3 + more,
            (_, Lay::Along) => 1 + more,
            _ => 3 + more,
        }
    }

    /// How far apart (m) its places are along the kerb.
    fn pitch_m(self) -> f32 {
        match (self.rack, self.lay) {
            (Rack::WheelSlots, Lay::Slanted) => 0.7,
            (Rack::WheelSlots, _) => 0.5,
            (Rack::Wave, _) => 0.6,
            (_, Lay::Along) => 2.2,
            _ => 1.1,
        }
    }

    /// Half its length (m) along the kerb, its bicycles and all.
    pub fn half_m(self) -> f64 {
        let ends = match self.lay {
            Lay::Along => 1.35,
            Lay::Slanted => 0.9,
            Lay::Across => 0.5,
        };
        f64::from(self.pitch_m()) * (self.places() - 1) as f64 * 0.5 + ends
    }

    /// The place `i`'s x, about its middle.
    fn place_x(self, i: usize) -> f32 {
        (i as f32 - (self.places() - 1) as f32 * 0.5) * self.pitch_m()
    }

    /// A number in `[0, 1)` for the bicycle or part `i`, by `salt`.
    fn roll(self, i: usize, salt: u32) -> f32 {
        let p = DVec2::new(i as f64, f64::from(self.variant));
        hash_at(p, salt ^ (self.rack as u32) << 8 ^ (self.lay as u32) << 12) as f32
    }
}

/// One pavement a rack may stand on: its kerb line from `from` along `axis` (unit), `len` m long,
/// `out` (unit) from the kerb to the walls, `width` m wide; `main`: beside a main street; `raised`:
/// a kerb's height over the carriageway, not paving at the ground's own height.
struct Pavement {
    from: DVec2,
    axis: DVec2,
    out: DVec2,
    len: f64,
    width: f64,
    main: bool,
    raised: bool,
}

/// Stands racks along `pavement` where `free` lets a rack's middle, `half` m to its ends, be, and
/// adds them to `occupied`.
fn along(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    pavement: &Pavement,
    spec: GenericSpec,
    occupied: &mut Vec<DVec2>,
    free: &dyn Fn(DVec2, f64) -> bool,
) {
    let cycling = spec.style.cycling();
    let chance = rack_chance(cycling, pavement.main, spec.year);
    let mut t = CORNER_CLEAR_M + TRY_EVERY_M * 0.5;
    while t < pavement.len - CORNER_CLEAR_M {
        let kerb = pavement.from + pavement.axis * t;
        t += TRY_EVERY_M;
        if hash_at(kerb, SALT_RACK) >= chance {
            continue;
        }
        let Some(kind) = kind_at(kerb, spec, pavement.width) else {
            continue;
        };
        let half = kind.half_m();
        let at = kerb + pavement.out * (KERB_GAP_M + kind.lay.depth_m() * 0.5);
        let ends = (t - TRY_EVERY_M).min(pavement.len - (t - TRY_EVERY_M));
        if ends < half + CORNER_CLEAR_M
            || !clear_of(at, occupied, half + POST_CLEAR_M)
            || !free(at, half)
        {
            continue;
        }
        if let Some(piece) = stand(ground, at, pavement, kind) {
            pieces.push(piece);
            occupied.push(at);
        }
    }
}

/// The kind of rack at `kerb`, if one fits a pavement `width` m wide.
fn kind_at(kerb: DVec2, spec: GenericSpec, width: f64) -> Option<RackKind> {
    let (rack, lay) = rack_in(spec.year, spec.style, width, hash_at(kerb, SALT_DESIGN))?;
    Some(RackKind {
        rack,
        lay,
        cycling: spec.style.cycling(),
        year: spec.year.0 as i16,
        variant: (hash_at(kerb, SALT_VARIANT) * f64::from(VARIANTS)) as u8,
    })
}

/// A rack of `kind` with its middle at `at`, leaning with its street; none on a steep one, by a
/// canal or in an escalator's way.
fn stand(ground: &impl Ground, at: DVec2, pavement: &Pavement, kind: RackKind) -> Option<Piece> {
    let half = kind.half_m();
    // Its own x runs so that +z is toward the walls, whichever way the street was drawn.
    let right = DVec2::new(pavement.out.y, -pavement.out.x);
    let ends = [at - right * half, at + right * half];
    if ends.iter().any(|&p| ground.canal_within(p, CANAL_CLEAR_M))
        || [ends[0], at, ends[1]]
            .iter()
            .any(|&p| ground.escalator_at(p))
    {
        return None;
    }
    let ends = ends.map(|p| match pavement.raised {
        true => v3(p, ground.road(p) + KERB_M as f32),
        false => v3(p, ground.ground(p)),
    });
    let run = ends[1] - ends[0];
    (run.y.abs() <= STEEPEST * run.length()).then_some(Piece::BikeRack { ends, kind })
}

/// Stands racks on the pavements of `streets`, each trimmed at its corners by `trims`.
#[allow(clippy::too_many_arguments)]
pub(super) fn place(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    trims: &[(f64, f64)],
    crossings: &[CrossingSpot],
    occupied: &mut Vec<DVec2>,
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    let stops: Vec<DVec2> = pieces
        .iter()
        .filter_map(|p| match p {
            Piece::BusStop { at, .. } => Some(DVec2::new(f64::from(at.x), f64::from(at.z))),
            _ => None,
        })
        .collect();
    for (s, &(ta, tb)) in streets.iter().zip(trims) {
        let axis = s.axis();
        for (k, sign) in [(0, -1.0), (1, 1.0)] {
            let track = match s.kerbs.cycle[k] {
                Cycle::Track => CYCLE_TRACK_M,
                _ => 0.0,
            };
            let out = axis.perp() * sign;
            // A sidewalk mapped as a path of its own is drawn apart from the kerb, on paving that
            // runs up to it (most of Manhattan's).
            let apart = s.kerbs.walked && s.kerbs.sidewalk_m == [0.0; 2];
            let width = match apart {
                true => sidewalk_m(s.half * 2.0, true).unwrap_or(0.0),
                false => s.kerbs.sidewalk_m[k],
            };
            let pavement = Pavement {
                from: s.a + axis * ta + out * (s.half + track),
                axis,
                out,
                len: s.a.distance(s.b) - ta - tb,
                width,
                main: s.half >= 3.5,
                raised: !apart,
            };
            let free = |p: DVec2, half: f64| {
                inside(p)
                    && !on_any_road(p, streets, 0.6)
                    && clear_of(p, &stops, half + STOP_CLEAR_M)
                    && crossings
                        .iter()
                        .all(|c| c.at.distance(p) >= half + c.half + CROSSING_CLEAR_M)
            };
            along(pieces, ground, &pavement, spec, occupied, &free);
        }
    }
}

/// Stands racks on one side of a generated block: its pavement's back runs `len` m from `a` along
/// `axis`, its kerb `w` m `out` from it.
pub(super) fn place_on_block(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, axis, out, len, w): (DVec2, DVec2, DVec2, f64, f64),
    spec: GenericSpec,
    occupied: &mut Vec<DVec2>,
) {
    let pavement = Pavement {
        from: a + out * w,
        axis,
        out: -out,
        len,
        width: w,
        main: w >= 3.0,
        raised: true,
    };
    along(pieces, ground, &pavement, spec, occupied, &|_, _| true);
}

const GALVANISED: [u8; 3] = [158, 164, 168];
const OLD_IRON: [u8; 3] = [62, 72, 64];
const CAST_RING: [u8; 3] = [186, 188, 186];
/// A rack's own steel, without bicycles.
fn rack_model(parts: &mut Parts, kind: RackKind) {
    let old = f64::from(kind.year) < 1950.0;
    let steel = match () {
        () if old => OLD_IRON,
        () if kind.variant.is_multiple_of(2) => GALVANISED,
        () => BLACK_STEEL,
    };
    let feet = -Vec3::Y * 0.1;
    for i in 0..kind.places() {
        let at = Vec3::X * kind.place_x(i);
        let turned = |p: Vec3| at + slot_turn(kind.lay) * p;
        match kind.rack {
            Rack::Staples => {
                let up = [
                    Vec3::new(-0.36, 0.0, 0.0) + feet,
                    Vec3::new(-0.36, 0.68, 0.0),
                    Vec3::new(-0.28, 0.78, 0.0),
                    Vec3::new(0.28, 0.78, 0.0),
                    Vec3::new(0.36, 0.68, 0.0),
                    Vec3::new(0.36, 0.0, 0.0) + feet,
                ];
                tube(parts.of(steel), &up.map(turned), 0.030);
            }
            Rack::PostAndRing => {
                parts.of(steel).prism(at + feet, at + Vec3::Y * 0.92, 0.032);
                let ring = circle(at + Vec3::Y * 0.70, 0.17, 12);
                tube(parts.of(CAST_RING), &ring, 0.028);
            }
            Rack::WheelSlots => {
                for z in [-0.045, 0.045] {
                    let hoop = [
                        Vec3::new(0.38, 0.02, z),
                        Vec3::new(0.42, 0.36, z),
                        Vec3::new(0.62, 0.44, z),
                        Vec3::new(0.82, 0.36, z),
                        Vec3::new(0.86, 0.02, z),
                    ];
                    tube(parts.of(steel), &hoop.map(turned), 0.012);
                }
            }
            Rack::Wave => {}
        }
    }
    let half = kind.place_x(kind.places() - 1) + kind.pitch_m() * 0.5;
    match kind.rack {
        // The rails its hoops stand on.
        Rack::WheelSlots => {
            for x in [0.38, 0.86] {
                let z = (slot_turn(kind.lay) * Vec3::X * x).z;
                let reach = half - kind.pitch_m() * 0.1;
                let rail = [-reach, reach].map(|x| Vec3::new(x, 0.02, z));
                let shift = Vec3::X * (slot_turn(kind.lay) * Vec3::X * x).x;
                tube(parts.of(steel), &rail.map(|p| p + shift), 0.022);
            }
        }
        // One tube, over between the bicycles and under each of them.
        Rack::Wave => {
            let steps = 8 * kind.places();
            let wave: Vec<Vec3> = (0..=steps)
                .map(|s| {
                    let x = -half + 2.0 * half * s as f32 / steps as f32;
                    let turn = TAU * (x + half) / kind.pitch_m();
                    Vec3::new(x, 0.47 + 0.36 * turn.cos(), 0.0)
                })
                .collect();
            tube(parts.of(steel), &wave, 0.030);
            for x in [-half, half] {
                let end = Vec3::new(x, 0.83, 0.0);
                tube(parts.of(steel), &[Vec3::new(x, -0.1, 0.0), end], 0.030);
            }
        }
        _ => {}
    }
}

/// The turn of a bicycle, heading +x, into its place: along the kerb, or with its front wheel
/// toward the kerb (−z).
fn slot_turn(lay: Lay) -> Quat {
    Quat::from_rotation_y(match lay {
        Lay::Along => 0.0,
        Lay::Slanted => FRAC_PI_4,
        Lay::Across => FRAC_PI_2,
    })
}

/// Where a rack's bicycles stand: each one's offset from its place across its own length, and the
/// lean (radians) that rests it on the rack.
fn berths(rack: Rack) -> &'static [(f32, f32)] {
    match rack {
        Rack::WheelSlots | Rack::Wave => &[(0.0, 0.05)],
        Rack::Staples | Rack::PostAndRing => &[(0.19, -0.10), (-0.19, 0.10)],
    }
}

/// The bicycles of a rack of `kind`, each in its place.
fn bicycles(parts: &mut Parts, kind: RackKind) {
    let year = YearCe(f64::from(kind.year));
    let old = year < YearCe(1950.0);
    let berths = berths(kind.rack);
    for i in 0..kind.places() * berths.len() {
        let place = i / berths.len();
        if f64::from(kind.roll(i, 1)) >= filled(kind.cycling) {
            continue;
        }
        let (across, lean) = berths[i % berths.len()];
        // One with a box is long: only the last place along the kerb has room for it.
        let room = kind.lay == Lay::Along && place + 1 == kind.places();
        let bike = bike_in(year, kind.cycling, room, f64::from(kind.roll(i, 2)));
        let paints: &[[u8; 3]] = if old { &OLD_PAINT } else { &PAINT };
        let paint = paints[(kind.roll(i, 3) * paints.len() as f32) as usize];
        let basket = kind.roll(i, 4) < if bike == Bike::StepThrough { 0.6 } else { 0.15 };
        let model = bicycle(bike, paint, basket, old);
        // Along a kerb they face either way.
        let about = kind.lay == Lay::Along && kind.roll(i, 5) < 0.5;
        let about = Quat::from_rotation_y(if about { std::f32::consts::PI } else { 0.0 });
        let lean = Quat::from_rotation_x(lean * (0.5 + kind.roll(i, 6)));
        let slack = Vec3::X * (kind.roll(i, 7) - 0.5) * 0.12;
        let wide = if bike == Bike::Cargo { 1.6 } else { 1.0 };
        let turn = slot_turn(kind.lay);
        let at = Vec3::X * kind.place_x(place);
        parts.append(&model, |p| {
            at + turn * (lean * (about * p) + slack + Vec3::Z * across * wide)
        });
    }
}

/// A rack of `kind` and its bicycles, one builder a colour.
pub fn rack_parts(kind: RackKind) -> HashMap<[u8; 3], Builder> {
    let mut parts = Parts::default();
    rack_model(&mut parts, kind);
    bicycles(&mut parts, kind);
    parts.0
}

/// Every colour of a rack or a bicycle.
pub fn colours() -> impl Iterator<Item = [u8; 3]> {
    let parts = [
        GALVANISED,
        BLACK_STEEL,
        OLD_IRON,
        CAST_RING,
        TYRE,
        CHROME,
        LEATHER,
        BLACK_SEAT,
        WICKER,
        BOX_WOOD,
    ];
    parts.into_iter().chain(OLD_PAINT).chain(PAINT)
}

/// Takes the racks away that turn out to be in the way once the tile's buildings stand: before the
/// `doors` with an awning, in a house or on a road, or by a railway.
pub(crate) fn clear(
    survey: &mut Survey,
    rails: Option<&RailClearance>,
    ground: &impl Ground,
    doors: &[Canopy],
) {
    let rack = |piece: &Piece| matches!(piece, Piece::BikeRack { .. });
    if !survey.chunks.values().any(|c| c.street.iter().any(rack)) {
        return;
    }
    let mut chunks = std::mem::take(&mut survey.chunks);
    for chunk in Arc::make_mut(&mut chunks).values_mut() {
        chunk.street.retain(|piece| {
            let Piece::BikeRack { ends, kind } = piece else {
                return true;
            };
            let depth = kind.lay.depth_m() * 0.5;
            let [a, b] = ends.map(|p| DVec2::new(f64::from(p.x), f64::from(p.z)));
            !doors
                .iter()
                .any(|door| before_door(*ends, depth as f32, door))
                && [a, (a + b) * 0.5, b]
                    .into_iter()
                    .all(|p| stands(survey, ground, p) && !by_railway(survey, rails, p, depth))
        });
    }
    survey.chunks = chunks;
}

/// Whether a rack between `ends`, `depth` m deep to either side, is before `door`.
fn before_door(ends: [Vec3; 2], depth: f32, door: &Canopy) -> bool {
    let [a, b] = ends.map(|p| super::turn(door.facing).inverse() * (p - door.at));
    let (low, high) = (a.min(b), a.max(b));
    let half = door.half_m() + depth;
    low.z < half && high.z > -half && low.x < door.depth + depth && high.x > 0.0
}

/// Whether something reaching `reach` m round `p` is in the way of a train, or in the bank a
/// railway beside the street runs on. Tracks in the street itself are level with it.
pub(super) fn by_railway(
    survey: &Survey,
    rails: Option<&RailClearance>,
    p: DVec2,
    reach: f64,
) -> bool {
    let far = DVec2::splat(reach + BANK_M);
    let near = rails.map(|rails| rails.surveyed_in(p - far, p + far));
    near.into_iter().flatten().any(|[a, b]| {
        let on_track = nearest_on(a, b, p);
        let in_street = survey
            .streets
            .beside(on_track, 0.0)
            .any(|(a, b, half)| nearest_on(a, b, on_track).distance(on_track) < half);
        let clear = if in_street { TRAM_M } else { BANK_M };
        on_track.distance(p) < reach + clear
    })
}

/// The point of the line from `a` to `b` nearest `p`.
fn nearest_on(a: DVec2, b: DVec2, p: DVec2) -> DVec2 {
    let d = b - a;
    a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)
}

/// Where a rack standing between `ends` ([`Piece::BikeRack`]) is, and its turn.
pub fn seat(ends: [Vec3; 2]) -> (Vec3, Quat) {
    let run = (ends[1] - ends[0]).normalize_or(Vec3::X);
    let across = run.cross(Vec3::Y).normalize_or(Vec3::Z);
    let turn = Quat::from_mat3(&bevy_math::Mat3::from_cols(run, across.cross(run), across));
    ((ends[0] + ends[1]) * 0.5, turn)
}

#[cfg(test)]
mod tests {
    use super::super::{Arm, Junction, Kerbs, furnish_block, furnish_generic};
    use super::*;
    use crate::street_signs::canopies::Make;
    use std::collections::HashSet;
    use timefly_core::settlement::city::street_detail::country_style;

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    struct Quay;
    impl Ground for Quay {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
        fn canal_within(&self, _: DVec2, _: f64) -> bool {
            true
        }
    }

    /// Escalators run along every sidewalk.
    struct Escalators;
    impl Ground for Escalators {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
        fn escalator_at(&self, _: DVec2) -> bool {
            true
        }
    }

    struct Hill;
    impl Ground for Hill {
        fn ground(&self, p: DVec2) -> f32 {
            p.x as f32 * 0.12
        }
    }

    fn amsterdam(year: f64) -> GenericSpec {
        let year = YearCe(year);
        GenericSpec {
            year,
            style: country_style("Amsterdam", "Netherlands", year),
        }
    }

    /// A street of 400 m along x from a crossing at the origin, its sidewalks `walk` m wide.
    fn furnished(ground: &impl Ground, spec: GenericSpec, walk: f64) -> Vec<Piece> {
        let kerbs = Kerbs {
            sidewalk_m: [walk; 2],
            walked: true,
            cycle: [Cycle::None; 2],
            cycle_path: false,
            surface: None,
            crossing: None,
            paving: crate::paving::CONCRETE,
            guessed: [false; 2],
        };
        let street = |b: DVec2| Street {
            a: DVec2::ZERO,
            b,
            half: 5.0,
            kerbs,
            one_way: false,
        };
        let ends = [DVec2::X * 400.0, DVec2::Y * 200.0, DVec2::Y * -200.0];
        let streets = ends.map(street);
        let junctions = [Junction {
            at: DVec2::ZERO,
            arms: ends
                .map(|end| Arm {
                    dir: end.normalize(),
                    half: 5.0,
                    inbound: true,
                })
                .to_vec(),
        }];
        let crossings = [CrossingSpot {
            at: DVec2::X * 200.0,
            axis: DVec2::X,
            half: 5.0,
        }];
        let mut pieces = vec![Piece::BusStop {
            at: Vec3::new(120.0, 0.0, 6.0),
            facing: 0.0,
            shelter: true,
            bench: true,
        }];
        let places = (&streets[..], &junctions[..]);
        furnish_generic(&mut pieces, ground, places, &crossings, spec, &|_| true);
        pieces
    }

    fn racks(pieces: &[Piece]) -> Vec<([Vec3; 2], RackKind)> {
        let rack = |p: &Piece| match p {
            Piece::BikeRack { ends, kind } => Some((*ends, *kind)),
            _ => None,
        };
        pieces.iter().filter_map(rack).collect()
    }

    /// The least distance from `p` to the line between `ends`, on the ground.
    fn gap(ends: [Vec3; 2], p: Vec3) -> f32 {
        let [a, b] = ends.map(|e| Vec3::new(e.x, 0.0, e.z));
        let d = b - a;
        let p = Vec3::new(p.x, 0.0, p.z);
        let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        (a + d * t).distance(p)
    }

    #[test]
    fn racks_stand_on_the_pavement_clear_of_what_is_there() {
        let pieces = furnished(&Flat, amsterdam(2026.0), 3.5);
        let racks = racks(&pieces);
        assert!(racks.len() >= 10, "{}", racks.len());
        for (ends, kind) in racks {
            let half_depth = kind.lay.depth_m() as f32 * 0.5;
            let middle = (ends[0] + ends[1]) * 0.5;
            // How far from the nearer street's middle.
            let off = middle.z.abs().min(middle.x.abs());
            assert!(off - half_depth >= 5.0 + 0.29, "over the kerb: {middle}");
            assert!(off + half_depth <= 5.0 + 3.5 - 0.89, "in the way: {middle}");
            for piece in &pieces {
                let (at, least) = match piece {
                    Piece::StreetLamp { at, .. } | Piece::UtilityPole { at, .. } => (at, 0.9),
                    Piece::BusStop { at, .. } => (at, 3.5),
                    _ => continue,
                };
                assert!(gap(ends, *at) >= least, "{middle} by {piece:?}");
            }
            assert!(
                (middle.x - 200.0).abs() > 4.0 || off > 100.0,
                "at a crossing"
            );
            assert!(middle.length() > 12.0, "at the corner");
        }
    }

    #[test]
    fn racks_wait_for_their_time_and_need_room_level_ground_and_no_quay() {
        let count = |ground: &dyn Fn() -> Vec<Piece>| racks(&ground()).len();
        assert_eq!(count(&|| furnished(&Flat, amsterdam(1857.0), 3.5)), 0);
        assert!(count(&|| furnished(&Flat, amsterdam(1929.0), 3.5)) > 0);
        assert_eq!(count(&|| furnished(&Flat, amsterdam(2026.0), 1.8)), 0);
        assert_eq!(count(&|| furnished(&Quay, amsterdam(2026.0), 3.5)), 0);
        assert_eq!(count(&|| furnished(&Escalators, amsterdam(2026.0), 3.5)), 0);
        let hill = racks(&furnished(&Hill, amsterdam(2026.0), 3.5));
        assert!(!hill.is_empty(), "the level streets have theirs");
        assert!(hill.iter().all(|r| r.0[0].x.abs() < 12.0), "on the slope");
    }

    #[test]
    fn a_generated_block_has_racks_with_their_backs_to_its_houses() {
        let corners = [(0.0, 0.0), (90.0, 0.0), (90.0, 90.0), (0.0, 90.0)].map(DVec2::from);
        let mut pieces = Vec::new();
        for k in 0..6 {
            let at = corners.map(|c| c + DVec2::X * 200.0 * f64::from(k));
            let mut occupied = Vec::new();
            let spec = amsterdam(2026.0);
            furnish_block(&mut pieces, &Flat, at, [3.5; 4], spec, &mut occupied);
        }
        let racks = racks(&pieces);
        assert!(racks.len() >= 6, "{}", racks.len());
        for (ends, _) in racks {
            let (at, turn) = seat(ends);
            let toward_walls = at + turn * Vec3::Z * 6.0;
            let x = toward_walls.x.rem_euclid(200.0);
            let inside = (0.0..=90.0).contains(&x) && (0.0..=90.0).contains(&toward_walls.z);
            assert!(inside, "{at} faces {toward_walls}");
        }
    }

    fn every_kind() -> Vec<RackKind> {
        let lays = [
            (Rack::WheelSlots, Lay::Across),
            (Rack::WheelSlots, Lay::Slanted),
            (Rack::Staples, Lay::Across),
            (Rack::Staples, Lay::Along),
            (Rack::PostAndRing, Lay::Along),
            (Rack::Wave, Lay::Across),
        ];
        let mut kinds = Vec::new();
        for (rack, lay) in lays {
            for year in [1929, 2026] {
                for variant in 0..VARIANTS {
                    kinds.push(RackKind {
                        rack,
                        lay,
                        cycling: Cycling::Much,
                        year,
                        variant,
                    });
                }
            }
        }
        kinds
    }

    #[test]
    fn a_rack_and_its_bicycles_stay_on_their_footprint() {
        let known: HashSet<[u8; 3]> = colours().collect();
        for kind in every_kind() {
            let parts = rack_parts(kind);
            let (half, depth) = (kind.half_m() as f32, kind.lay.depth_m() as f32 * 0.5);
            let mut faces = 0;
            for (colour, part) in &parts {
                assert!(known.contains(colour), "{colour:?} is not in the list");
                faces += part.faces().count();
                for p in part.positions() {
                    let on = p.x.abs() <= half + 0.05 && p.z.abs() <= depth + 0.1;
                    assert!(on && p.y > -0.11 && p.y < 1.3, "{kind:?}: {p}");
                }
            }
            assert!((200..7_000).contains(&faces), "{kind:?}: {faces}");
        }
    }

    #[test]
    fn a_tube_faces_outward() {
        let mut b = Builder::default();
        let ends = [Vec3::new(0.3, 0.0, 0.1), Vec3::new(1.0, 2.0, -0.4)];
        tube(&mut b, &ends, 0.1);
        let axis = (ends[1] - ends[0]).normalize();
        for [p, q, r] in b.faces() {
            let from = (p + q + r) / 3.0 - ends[0];
            let out = from - axis * from.dot(axis);
            assert!((q - p).cross(r - p).dot(out) > 0.0);
        }
    }

    #[test]
    fn every_form_stands_on_its_wheels() {
        for bike in [
            Bike::Roadster,
            Bike::StepThrough,
            Bike::Racer,
            Bike::Mountain,
            Bike::Cargo,
        ] {
            let parts = bicycle(bike, PAINT[2], true, false);
            let points = || parts.0.values().flat_map(|b| b.positions());
            let low = points().map(|p| p.y).fold(f32::MAX, f32::min);
            let high = points().map(|p| p.y).fold(f32::MIN, f32::max);
            let long = points().map(|p| p.x.abs()).fold(0.0, f32::max);
            assert!(low.abs() < 0.02, "{bike:?}: {low}");
            assert!((0.95..1.25).contains(&high), "{bike:?}: {high}");
            let most = if bike == Bike::Cargo { 1.4 } else { 0.95 };
            assert!((0.8..most).contains(&long), "{bike:?}: {long}");
        }
    }

    #[test]
    fn an_awning_takes_the_place_of_the_rack_before_its_door() {
        let kind = every_kind()[0];
        let rack = |x: f32| Piece::BikeRack {
            ends: [Vec3::new(x - 1.5, 0.0, 3.0), Vec3::new(x + 1.5, 0.0, 3.0)],
            kind,
        };
        let door = Canopy {
            at: Vec3::ZERO,
            // Toward +z.
            facing: super::super::yaw(DVec2::Y),
            width: 2.5,
            depth: 3.0,
            make: Make::Marquee,
        };
        assert_eq!(left(&[rack(1.0), rack(12.0)], None, &[door]), [rack(12.0)]);
    }

    /// What [`clear`] leaves of `pieces` beside a street 10 m wide along x.
    fn left(pieces: &[Piece], rails: Option<&RailClearance>, doors: &[Canopy]) -> Vec<Piece> {
        let mut survey = Survey::default();
        let (a, b) = (DVec2::new(-60.0, -5.0), DVec2::new(60.0, -5.0));
        Arc::make_mut(&mut survey.streets).insert(1, a, b, 5.0);
        for piece in pieces {
            survey.lay_street_piece(piece.clone());
        }
        clear(&mut survey, rails, &Flat, doors);
        let mut left: Vec<Piece> = survey
            .chunks
            .values()
            .flat_map(|c| c.street.clone())
            .collect();
        left.sort_by(|a, b| a.anchor().x.total_cmp(&b.anchor().x));
        left
    }

    #[test]
    fn racks_keep_off_roads_and_out_of_railway_banks_but_line_tram_streets() {
        let kind = every_kind()[0];
        let rack = |x: f32, z: f32| Piece::BikeRack {
            ends: [Vec3::new(x - 1.5, 0.0, z), Vec3::new(x + 1.5, 0.0, z)],
            kind,
        };
        let pieces = [rack(0.0, 1.3), rack(10.0, -0.5)];
        assert_eq!(left(&pieces, None, &[]), pieces[..1], "on the road");
        let track = |z: f64| {
            let ends = [DVec2::new(-60.0, z), DVec2::new(60.0, z)];
            RailClearance::of_surveyed(&[ends])
        };
        assert_eq!(left(&pieces[..1], Some(&track(-2.5)), &[]), pieces[..1]);
        assert!(left(&pieces[..1], Some(&track(-1.0)), &[]).is_empty());
        assert!(left(&pieces[..1], Some(&track(6.0)), &[]).is_empty());
        assert_eq!(left(&pieces[..1], Some(&track(9.0)), &[]), pieces[..1]);
    }

    #[test]
    fn racks_stand_at_the_kerb_where_the_sidewalk_is_mapped_apart() {
        let racks = racks(&furnished(&Flat, amsterdam(2026.0), 0.0));
        assert!(racks.len() >= 10, "{}", racks.len());
        assert!(racks.iter().all(|(ends, _)| ends[0].y == 0.0));
    }
}
