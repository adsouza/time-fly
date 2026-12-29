//! Procedural generic street details placed from street geometry alone (no extra map data):
//! street lamps, telephone/utility poles with overhead sagged wires, cast-iron sewer lids and
//! kerb-side storm grates, pedestrian curb ramps (no private-car driveways), traffic-calming
//! curb bumpouts, and bicycle racks ([`super::bike_racks`]).

use std::collections::HashMap;
use std::f64::consts::PI;

use bevy_math::{DVec2, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::street_detail::{
    bumpouts_in, curb_ramps_in, lamp_style_in, sewers_in, tactile_paving_in, utility_poles_in,
};
use timefly_geom::Builder;

use super::signals::MAST_POLE;
use super::{
    CANAL_CLEAR_M, CROSSING_DEPTH_M, CROSSING_REACH_M, CYCLE_TRACK_M, Cycle, Ground,
    JUNCTION_REACH_M, Junction, KERB, KERB_M, Kind, LampStyle, Markings, Mounting, PAINT_RISE,
    POLE, Piece, Placed, SIDEWALK, SIGN, SIGNAL_CROSSING_M, Street, Style, heading, quad_up,
    trim_m, turn, v3, wall, yaw,
};

const LAMP_POST: [u8; 3] = [46, 50, 52];
const LAMP_GLOW: [u8; 3] = [242, 232, 198];
const WOOD_POLE: [u8; 3] = [108, 86, 66];
const CONCRETE_POLE: [u8; 3] = [158, 156, 150];
const WIRE: [u8; 3] = [36, 38, 40];
const FENCE_POST: [u8; 3] = [122, 118, 108];
const IRON_RIM: [u8; 3] = [56, 58, 60];
const IRON: [u8; 3] = [74, 76, 78];
const GRATE_SLOT: [u8; 3] = [28, 30, 32];
const RAMP_CONCRETE: [u8; 3] = [192, 188, 180];
const TACTILE: [u8; 3] = [214, 178, 52];
const PLANTER_GREEN: [u8; 3] = [86, 122, 72];

const BUMPOUT_DEPTH_M: f64 = 1.35;
const BUMPOUT_BLOCK_DEPTH_M: f64 = 1.3;
const BUMPOUT_EDGE_HALF_M: f64 = 2.0;
const BUMPOUT_BASE_HALF_M: f64 = 3.0;
const RAMP_HALF_M: f64 = 0.8;
const RAMP_APRON_M: f64 = 0.45;
const RAMP_LANDING_M: f64 = 0.65;
const RAMP_ROAD_RISE: f32 = 0.025;
const RAMP_TOP_RISE: f32 = KERB_M as f32 + 0.014;

const SALT_BUMPOUT: u32 = 0xB011_0001;
const SALT_BUMPOUT_J: u32 = 0xB011_0002;
const SALT_PLANTER: u32 = 0xB011_0003;
const SALT_MANHOLE: u32 = 0x5E0E_0001;
const SALT_TRANSFORMER: u32 = 0x7A45_0001;

/// Era and regional style governing generic procedural street furniture.
#[derive(Copy, Clone, Debug)]
pub struct GenericSpec {
    pub year: YearCe,
    pub style: Style,
}

/// A pedestrian crossing location along a street (either mapped or implied by a signalled
/// junction).
#[derive(Copy, Clone, Debug)]
pub struct CrossingSpot {
    pub at: DVec2,
    pub axis: DVec2,
    pub half: f64,
}

/// Deterministic spatial hash in `[0.0, 1.0)` quantised to a 1 m grid.
pub(crate) fn hash_at(p: DVec2, salt: u32) -> f64 {
    let x = p.x.round() as i64 as u64;
    let z = p.y.round() as i64 as u64;
    let mut h = x
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(z.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(u64::from(salt).wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f64 / ((1u64 << 53) as f64)
}

pub(super) fn clear_of(p: DVec2, others: &[DVec2], min_m: f64) -> bool {
    let sq = min_m * min_m;
    others.iter().all(|&q| q.distance_squared(p) >= sq)
}

pub(super) fn on_any_road(p: DVec2, streets: &[Street], margin_m: f64) -> bool {
    streets.iter().any(|s| s.nearest(p).1 < s.half + margin_m)
}

fn nearest_street(streets: &[Street], p: DVec2, reach: f64) -> Option<&Street> {
    streets
        .iter()
        .map(|s| (s, s.nearest(p).1))
        .filter(|(_, d)| *d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s)
}

fn trim_at(end: DVec2, axis_out: DVec2, half: f64, junctions: &[Junction]) -> f64 {
    let Some(j) = junctions
        .iter()
        .find(|j| j.arms.len() >= 3 && j.at.distance(end) < 0.5)
    else {
        return 0.0;
    };
    let others: Vec<_> = j
        .arms
        .iter()
        .filter(|a| a.dir.dot(axis_out) < 0.99)
        .copied()
        .collect();
    let arm = super::Arm {
        dir: axis_out,
        half,
        inbound: true,
    };
    trim_m(&arm, &others)
}

fn push_crossing(out: &mut Vec<CrossingSpot>, spot: CrossingSpot) {
    if out.iter().all(|c| c.at.distance_squared(spot.at) >= 16.0) {
        out.push(spot);
    }
}

/// Collects mapped crossings and signalled-junction implied approach crossings, deduplicated
/// within 4 m.
pub fn collect_crossings(
    furniture: &[Placed],
    streets: &[Street],
    junctions: &[Junction],
    markings: &dyn Fn(Style) -> Option<Markings>,
) -> Vec<CrossingSpot> {
    let mut out = Vec::new();
    let mapped: Vec<DVec2> = furniture
        .iter()
        .filter(|f| matches!(f.kind, Kind::Crossing { .. }))
        .map(|f| DVec2::from(f.at))
        .collect();
    for f in furniture {
        if matches!(f.kind, Kind::Crossing { .. })
            && let Some(s) = nearest_street(streets, DVec2::from(f.at), CROSSING_REACH_M)
        {
            let (q, _) = s.nearest(DVec2::from(f.at));
            push_crossing(
                &mut out,
                CrossingSpot {
                    at: q,
                    axis: s.axis(),
                    half: s.half,
                },
            );
        }
    }
    let mut signalled = Vec::<DVec2>::new();
    for f in furniture {
        if !matches!(f.kind, Kind::Signal { .. }) || markings(f.style).is_none() {
            continue;
        }
        let p = DVec2::from(f.at);
        let Some((j, _)) = junctions
            .iter()
            .filter(|j| j.arms.len() >= 3)
            .map(|j| (j, j.at.distance(p)))
            .filter(|(_, d)| *d <= JUNCTION_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        if !clear_of(j.at, &signalled, 18.0) {
            continue;
        }
        signalled.push(j.at);
        for arm in j.arms.iter().filter(|a| a.inbound) {
            let others: Vec<_> = j.arms.iter().filter(|o| *o != arm).copied().collect();
            let back = trim_m(arm, &others) + CROSSING_DEPTH_M * 0.5 + 1.0;
            let at = j.at + arm.dir * back;
            let covered = mapped.iter().any(|c| {
                let rel = *c - j.at;
                rel.dot(arm.dir) > 0.0
                    && rel.perp_dot(arm.dir).abs() <= arm.half + 2.0
                    && c.distance(at) < SIGNAL_CROSSING_M
            });
            if !covered {
                push_crossing(
                    &mut out,
                    CrossingSpot {
                        at,
                        axis: arm.dir,
                        half: arm.half,
                    },
                );
            }
        }
    }
    out
}

/// Adds procedural lamps, utility poles with wires, sewer lids/grates, pedestrian curb ramps, curb
/// bumpouts and bicycle racks onto mapped streets within `inside`.
pub fn furnish_generic(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (streets, junctions): (&[Street], &[Junction]),
    crossings: &[CrossingSpot],
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    let mut occupied: Vec<DVec2> = pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Signal { at, .. } | Piece::BusStop { at, .. } => {
                Some(DVec2::new(f64::from(at.x), f64::from(at.z)))
            }
            _ => None,
        })
        .collect();
    let trims: Vec<(f64, f64)> = streets
        .iter()
        .map(|s| {
            let axis = s.axis();
            (
                trim_at(s.a, axis, s.half, junctions),
                trim_at(s.b, -axis, s.half, junctions),
            )
        })
        .collect();
    let bumpouts = place_bumpouts(pieces, ground, streets, junctions, crossings, spec, inside);
    place_curb_ramps(
        pieces, ground, streets, junctions, crossings, &bumpouts, spec, inside,
    );
    place_sewer_lids(
        pieces, ground, streets, junctions, &trims, crossings, &bumpouts, spec, inside,
    );
    place_street_lamps(pieces, ground, streets, &trims, &mut occupied, spec, inside);
    place_utility_poles_and_wires(pieces, ground, streets, &trims, &mut occupied, spec, inside);
    super::bike_racks::place(
        pieces,
        ground,
        streets,
        &trims,
        crossings,
        &mut occupied,
        spec,
        inside,
    );
}

fn bumpout_clear(
    edge_pts: [DVec2; 2],
    kerb_mid: DVec2,
    street: &Street,
    streets: &[Street],
    ground: &impl Ground,
) -> bool {
    if ground.canal_within(kerb_mid, CANAL_CLEAR_M) {
        return false;
    }
    let self_mid = (street.a + street.b) * 0.5;
    edge_pts.iter().all(|&pt| {
        streets.iter().all(|o| {
            let o_mid = (o.a + o.b) * 0.5;
            if o_mid.distance_squared(self_mid) < 1e-4 {
                return true;
            }
            o.nearest(pt).1 > o.half + 0.5
        })
    })
}

fn emit_bumpout(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    centre: DVec2,
    axis: DVec2,
    out_n: DVec2,
    depth: f64,
) {
    let e0 = centre - axis * BUMPOUT_EDGE_HALF_M - out_n * depth;
    let e1 = centre + axis * BUMPOUT_EDGE_HALF_M - out_n * depth;
    let b0 = centre - axis * BUMPOUT_BASE_HALF_M;
    let b1 = centre + axis * BUMPOUT_BASE_HALF_M;
    pieces.push(Piece::Bumpout {
        edge: [v3(e0, ground.road(e0)), v3(e1, ground.road(e1))],
        base: [
            v3(b0, ground.road(b0) + KERB_M as f32),
            v3(b1, ground.road(b1) + KERB_M as f32),
        ],
        rise: KERB_M as f32,
        planter: hash_at(centre, SALT_PLANTER) < 0.5,
    });
}

fn try_crossing_bumpout(
    pieces: &mut Vec<Piece>,
    bumpouts: &mut Vec<(DVec2, f64)>,
    ground: &impl Ground,
    streets: &[Street],
    spot: &CrossingSpot,
    inside: &dyn Fn(DVec2) -> bool,
) {
    let Some(street) = nearest_street(streets, spot.at, CROSSING_REACH_M) else {
        return;
    };
    if street.half < 3.5 || hash_at(spot.at, SALT_BUMPOUT) >= 0.40 {
        return;
    }
    let axis = street.axis();
    let n = axis.perp();
    for (k, sign) in [(0, -1.0), (1, 1.0)] {
        if street.kerbs.sidewalk_m[k] <= 0.0
            || matches!(street.kerbs.cycle[k], Cycle::Lane | Cycle::Track)
        {
            continue;
        }
        let out_n = n * sign;
        let kerb_mid = spot.at + out_n * street.half;
        if !inside(kerb_mid) {
            continue;
        }
        let edge_pts = [
            kerb_mid - axis * BUMPOUT_EDGE_HALF_M - out_n * BUMPOUT_DEPTH_M,
            kerb_mid + axis * BUMPOUT_EDGE_HALF_M - out_n * BUMPOUT_DEPTH_M,
        ];
        if bumpout_clear(edge_pts, kerb_mid, street, streets, ground) {
            emit_bumpout(pieces, ground, kerb_mid, axis, out_n, BUMPOUT_DEPTH_M);
            bumpouts.push((kerb_mid, BUMPOUT_DEPTH_M));
        }
    }
}

fn place_bumpouts(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    junctions: &[Junction],
    crossings: &[CrossingSpot],
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) -> Vec<(DVec2, f64)> {
    let mut bumpouts = Vec::new();
    if !bumpouts_in(spec.year) {
        return bumpouts;
    }
    for spot in crossings {
        try_crossing_bumpout(pieces, &mut bumpouts, ground, streets, spot, inside);
    }
    for j in junctions.iter().filter(|j| j.arms.len() >= 3) {
        if hash_at(j.at, SALT_BUMPOUT_J) >= 0.25 {
            continue;
        }
        for arm in &j.arms {
            if arm.half < 3.5 {
                continue;
            }
            let others: Vec<_> = j.arms.iter().filter(|o| *o != arm).copied().collect();
            let centre = j.at + arm.dir * (trim_m(arm, &others) + 3.5);
            if crossings.iter().any(|c| c.at.distance(centre) < 10.0) {
                continue;
            }
            let Some(street) = nearest_street(streets, centre, CROSSING_REACH_M) else {
                continue;
            };
            let n = street.axis().perp();
            for (k, sign) in [(0, -1.0), (1, 1.0)] {
                if street.kerbs.sidewalk_m[k] <= 0.0
                    || matches!(street.kerbs.cycle[k], Cycle::Lane | Cycle::Track)
                {
                    continue;
                }
                let out_n = n * sign;
                let kerb_mid = centre + out_n * street.half;
                if !inside(kerb_mid) || bumpouts.iter().any(|(b, _)| b.distance(kerb_mid) < 6.0) {
                    continue;
                }
                let edge_pts = [
                    kerb_mid - arm.dir * BUMPOUT_EDGE_HALF_M - out_n * BUMPOUT_DEPTH_M,
                    kerb_mid + arm.dir * BUMPOUT_EDGE_HALF_M - out_n * BUMPOUT_DEPTH_M,
                ];
                if bumpout_clear(edge_pts, kerb_mid, street, streets, ground) {
                    emit_bumpout(pieces, ground, kerb_mid, arm.dir, out_n, BUMPOUT_DEPTH_M);
                    bumpouts.push((kerb_mid, BUMPOUT_DEPTH_M));
                }
            }
        }
    }
    bumpouts
}

fn emit_ramp(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    lip_mid: DVec2,
    axis: DVec2,
    out_n: DVec2,
    tactile: bool,
) {
    let e0 = lip_mid - axis * RAMP_HALF_M - out_n * RAMP_APRON_M;
    let e1 = lip_mid + axis * RAMP_HALF_M - out_n * RAMP_APRON_M;
    let l0 = lip_mid - axis * RAMP_HALF_M;
    let l1 = lip_mid + axis * RAMP_HALF_M;
    let b0 = l0 + out_n * RAMP_LANDING_M;
    let b1 = l1 + out_n * RAMP_LANDING_M;
    pieces.push(Piece::CurbRamp {
        edge: [
            v3(e0, ground.road(e0) + RAMP_ROAD_RISE),
            v3(e1, ground.road(e1) + RAMP_ROAD_RISE),
        ],
        lip: [
            v3(l0, ground.road(l0) + RAMP_TOP_RISE),
            v3(l1, ground.road(l1) + RAMP_TOP_RISE),
        ],
        back: [
            v3(b0, ground.road(b0) + RAMP_TOP_RISE),
            v3(b1, ground.road(b1) + RAMP_TOP_RISE),
        ],
        tactile,
    });
}

fn bumpout_depth_near(kerb_pt: DVec2, bumpouts: &[(DVec2, f64)]) -> Option<f64> {
    bumpouts
        .iter()
        .find(|(b, _)| b.distance(kerb_pt) < 3.0)
        .map(|(_, d)| *d)
}

#[allow(clippy::too_many_arguments)]
fn try_ramp_side(
    pieces: &mut Vec<Piece>,
    placed: &mut Vec<DVec2>,
    ground: &impl Ground,
    street: &Street,
    at: DVec2,
    (k, out_n): (usize, DVec2),
    bumpouts: &[(DVec2, f64)],
    tactile: bool,
    min_sep: f64,
    inside: &dyn Fn(DVec2) -> bool,
) {
    if street.kerbs.sidewalk_m[k] <= 0.0 {
        return;
    }
    let normal_kerb = at + out_n * street.half;
    let off = if let Some(d) = bumpout_depth_near(normal_kerb, bumpouts) {
        street.half - d
    } else if street.kerbs.cycle[k] == Cycle::Track {
        street.half + CYCLE_TRACK_M
    } else {
        street.half
    };
    let lip_mid = at + out_n * off;
    if !inside(lip_mid)
        || ground.canal_within(lip_mid, CANAL_CLEAR_M)
        || !clear_of(lip_mid, placed, min_sep)
    {
        return;
    }
    emit_ramp(pieces, ground, lip_mid, street.axis(), out_n, tactile);
    placed.push(lip_mid);
}

#[allow(clippy::too_many_arguments)]
fn place_curb_ramps(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    junctions: &[Junction],
    crossings: &[CrossingSpot],
    bumpouts: &[(DVec2, f64)],
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    if !curb_ramps_in(spec.year) {
        return;
    }
    let tactile = tactile_paving_in(spec.year);
    let mut placed = Vec::new();
    for spot in crossings {
        let Some(street) = nearest_street(streets, spot.at, CROSSING_REACH_M) else {
            continue;
        };
        let n = street.axis().perp();
        for (k, sign) in [(0, -1.0), (1, 1.0)] {
            try_ramp_side(
                pieces,
                &mut placed,
                ground,
                street,
                spot.at,
                (k, n * sign),
                bumpouts,
                tactile,
                4.0,
                inside,
            );
        }
    }
    for j in junctions.iter().filter(|j| j.arms.len() >= 3) {
        for arm in &j.arms {
            let others: Vec<_> = j.arms.iter().filter(|o| *o != arm).copied().collect();
            let at = j.at + arm.dir * (trim_m(arm, &others) + 1.8);
            let Some(street) = nearest_street(streets, at, CROSSING_REACH_M) else {
                continue;
            };
            let n = street.axis().perp();
            for (k, sign) in [(0, -1.0), (1, 1.0)] {
                try_ramp_side(
                    pieces,
                    &mut placed,
                    ground,
                    street,
                    at,
                    (k, n * sign),
                    bumpouts,
                    tactile,
                    6.0,
                    inside,
                );
            }
        }
    }
}

fn try_emit_lid(
    pieces: &mut Vec<Piece>,
    placed: &mut Vec<DVec2>,
    ground: &impl Ground,
    p: DVec2,
    (yaw_rad, grate, min_sep): (f32, bool, f64),
    inside: &dyn Fn(DVec2) -> bool,
) {
    if !inside(p) || ground.canal_within(p, CANAL_CLEAR_M) || !clear_of(p, placed, min_sep) {
        return;
    }
    pieces.push(Piece::SewerLid {
        at: v3(p, ground.road(p) + PAINT_RISE),
        yaw: yaw_rad,
        grate,
    });
    placed.push(p);
}

#[allow(clippy::too_many_arguments)]
fn place_sewer_lids(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    junctions: &[Junction],
    trims: &[(f64, f64)],
    crossings: &[CrossingSpot],
    bumpouts: &[(DVec2, f64)],
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    if !sewers_in(spec.year) {
        return;
    }
    let mut manholes = Vec::new();
    let mut grates = Vec::new();
    for j in junctions.iter().filter(|j| j.arms.len() >= 3) {
        if nearest_street(streets, j.at, 1.5).is_none() {
            continue;
        }
        let off = DVec2::new(
            (hash_at(j.at, SALT_MANHOLE) - 0.5) * 1.0,
            (hash_at(j.at, SALT_MANHOLE ^ 7) - 0.5) * 1.0,
        );
        try_emit_lid(
            pieces,
            &mut manholes,
            ground,
            j.at + off,
            (0.0, false, 14.0),
            inside,
        );
    }
    for (s, &(ta, tb)) in streets.iter().zip(trims) {
        let len = s.a.distance(s.b);
        let axis = s.axis();
        let n = axis.perp();
        let lid_yaw = yaw(axis);
        let mut t = ta + 12.0;
        while t <= len - tb - 12.0 {
            let side = if hash_at(s.a + axis * t, SALT_MANHOLE) < 0.5 {
                -0.7
            } else {
                0.7
            };
            let p = s.a + axis * t + n * side;
            try_emit_lid(
                pieces,
                &mut manholes,
                ground,
                p,
                (lid_yaw, false, 18.0),
                inside,
            );
            t += 38.0;
        }
        let mut grate_ts = Vec::new();
        if len - ta - tb >= 10.0 {
            grate_ts.push(ta + 4.5);
            grate_ts.push(len - tb - 4.5);
            let mut g = ta + 34.0;
            while g < len - tb - 12.0 {
                grate_ts.push(g);
                g += 34.0;
            }
        }
        for gt in grate_ts {
            let centre = s.a + axis * gt;
            if crossings.iter().any(|c| c.at.distance(centre) < 3.5) {
                continue;
            }
            for (k, sign) in [(0, -1.0), (1, 1.0)] {
                if s.kerbs.sidewalk_m[k] <= 0.0 {
                    continue;
                }
                let kerb_pt = centre + n * sign * s.half;
                if bumpouts.iter().any(|(b, _)| b.distance(kerb_pt) < 3.5) {
                    continue;
                }
                let p = centre + n * sign * (s.half - 0.35);
                try_emit_lid(
                    pieces,
                    &mut grates,
                    ground,
                    p,
                    (lid_yaw, true, 14.0),
                    inside,
                );
            }
        }
    }
}

fn place_street_lamps(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    trims: &[(f64, f64)],
    occupied: &mut Vec<DVec2>,
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    let Some(lamp_style) = lamp_style_in(spec.year) else {
        return;
    };
    let mut placed_lamps = Vec::new();
    for (s, &(ta, tb)) in streets.iter().zip(trims) {
        let len = s.a.distance(s.b);
        let spacing = if s.half >= 4.0 { 28.0 } else { 32.0 };
        let axis = s.axis();
        let n = axis.perp();
        let reach = if lamp_style == LampStyle::Lantern {
            0.0
        } else {
            (s.half as f32 * 0.35).clamp(1.2, 2.2)
        };
        for (k, sign) in [(0, -1.0), (1, 1.0)] {
            if s.kerbs.sidewalk_m[k] < 1.2 {
                continue;
            }
            let track_w = if s.kerbs.cycle[k] == Cycle::Track {
                CYCLE_TRACK_M
            } else {
                0.0
            };
            let out_n = n * sign;
            let mut t = ta + 5.0 + if k == 1 { spacing * 0.5 } else { 0.0 };
            while t <= len - tb - 5.0 {
                let p = s.a + axis * t + out_n * (s.half + track_w + 0.55);
                if inside(p)
                    && !ground.canal_within(p, CANAL_CLEAR_M)
                    && !ground.escalator_at(p)
                    && !on_any_road(p, streets, 0.3)
                    && clear_of(p, occupied, 5.0)
                    && clear_of(p, &placed_lamps, 16.0)
                {
                    pieces.push(Piece::StreetLamp {
                        at: v3(p, ground.road(p) + KERB_M as f32),
                        facing: yaw(-out_n),
                        reach,
                        style: lamp_style,
                    });
                    occupied.push(p);
                    placed_lamps.push(p);
                }
                t += spacing;
            }
        }
    }
}

struct PoleCandidate {
    p: DVec2,
    at: Vec3,
    canon_axis: DVec2,
    out_n: DVec2,
    height: f32,
}

fn wire_attach(pole: &PoleCandidate, lateral: f32, drop: f32) -> Vec3 {
    let side = DVec2::new(pole.out_n.x, pole.out_n.y) * f64::from(lateral);
    Vec3::new(
        pole.at.x + side.x as f32,
        pole.at.y + pole.height - drop,
        pole.at.z + side.y as f32,
    )
}

fn emit_wire_bundle(pieces: &mut Vec<Piece>, a: &PoleCandidate, b: &PoleCandidate, dist: f64) {
    let top_sag = (dist as f32 * 0.016).clamp(0.25, 0.85);
    let low_sag = (dist as f32 * 0.018).clamp(0.30, 0.95);
    for (lateral, drop, sag) in [
        (-0.72, 0.42, top_sag),
        (0.72, 0.42, top_sag),
        (0.35, 1.25, low_sag),
    ] {
        pieces.push(Piece::Wire {
            a: wire_attach(a, lateral, drop),
            b: wire_attach(b, lateral, drop),
            sag,
        });
    }
}

fn pick_pole_side(s: &Street, canon_right: DVec2) -> Option<(usize, DVec2)> {
    let street_right = s.axis().perp();
    let right_k = usize::from(street_right.dot(canon_right) > 0.0);
    let other_k = 1 - right_k;
    let k = if s.kerbs.sidewalk_m[right_k] > 0.0 {
        right_k
    } else if s.kerbs.sidewalk_m[other_k] > 0.0 {
        other_k
    } else {
        return None;
    };
    let sign = if k == 1 { 1.0 } else { -1.0 };
    Some((k, street_right * sign))
}

fn place_utility_poles_and_wires(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    streets: &[Street],
    trims: &[(f64, f64)],
    occupied: &mut Vec<DVec2>,
    spec: GenericSpec,
    inside: &dyn Fn(DVec2) -> bool,
) {
    let concrete = spec.style.mounting() == Mounting::Horizontal
        || (spec.year >= 1970.0
            && !spec.style.green_lanes()
            && spec.style.mounting() == Mounting::Posts);
    let height = if concrete { 9.2 } else { 8.8 };
    let mut candidates = Vec::<PoleCandidate>::new();
    let mut pole_pts = Vec::<DVec2>::new();
    for (s, &(ta, tb)) in streets.iter().zip(trims) {
        if !utility_poles_in(spec.year, spec.style, s.half * 2.0) {
            continue;
        }
        let axis = s.axis();
        let canon_axis = if axis.x < -1e-6 || (axis.x.abs() <= 1e-6 && axis.y < 0.0) {
            -axis
        } else {
            axis
        };
        let Some((k, out_n)) = pick_pole_side(s, canon_axis.perp()) else {
            continue;
        };
        let track_w = if s.kerbs.cycle[k] == Cycle::Track {
            CYCLE_TRACK_M
        } else {
            0.0
        };
        let offset = s.half + track_w + (s.kerbs.sidewalk_m[k] * 0.45).clamp(0.45, 0.95);
        let len = s.a.distance(s.b);
        let mut t = ta + 6.0;
        while t <= len - tb - 6.0 {
            let p = s.a + axis * t + out_n * offset;
            if !ground.canal_within(p, CANAL_CLEAR_M)
                && !ground.escalator_at(p)
                && !on_any_road(p, streets, 0.3)
                && clear_of(p, occupied, 4.5)
                && clear_of(p, &pole_pts, 22.0)
            {
                let at = v3(p, ground.road(p) + KERB_M as f32);
                if inside(p) {
                    pieces.push(Piece::UtilityPole {
                        at,
                        crossarm: yaw(out_n),
                        height,
                        concrete,
                    });
                    occupied.push(p);
                }
                pole_pts.push(p);
                candidates.push(PoleCandidate {
                    p,
                    at,
                    canon_axis,
                    out_n,
                    height,
                });
            }
            t += 38.0;
        }
    }
    for (i, a) in candidates.iter().enumerate() {
        let next = candidates
            .iter()
            .enumerate()
            .filter(|&(j, b)| {
                if j == i || a.canon_axis.dot(b.canon_axis).abs() <= 0.85 {
                    return false;
                }
                let diff = b.p - a.p;
                let dist = diff.length();
                if !(12.0..=52.0).contains(&dist) {
                    return false;
                }
                let dir = diff / dist;
                dir.dot(a.canon_axis) > 0.88 && diff.perp_dot(a.canon_axis).abs() < 3.5
            })
            .min_by(|(_, x), (_, y)| {
                x.p.distance_squared(a.p)
                    .total_cmp(&y.p.distance_squared(a.p))
            });
        if let Some((_, b)) = next
            && inside((a.p + b.p) * 0.5)
        {
            emit_wire_bundle(pieces, a, b, a.p.distance(b.p));
        }
    }
}

/// Furnishes one generated city block's four sides with bumpouts, pedestrian curb ramps, sewer
/// lids/grates, street lamps, utility poles with wires, and bicycle racks.
pub fn furnish_block(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    corners: [DVec2; 4],
    sidewalk_m: [f32; 4],
    spec: GenericSpec,
    occupied: &mut Vec<DVec2>,
) {
    let centre = corners.iter().copied().sum::<DVec2>() / 4.0;
    for k in 0..4 {
        let w = f64::from(sidewalk_m[k]);
        if w <= 0.0 {
            continue;
        }
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let Some(axis) = (b - a).try_normalize() else {
            continue;
        };
        let len = a.distance(b);
        let mut out = axis.perp();
        if out.dot((a + b) * 0.5 - centre) < 0.0 {
            out = -out;
        }
        let half = (w * 1.5).clamp(2.5, 5.5);
        let canonical = out.x + out.y > 0.0;
        let bumpout_pts = furnish_block_ramps(pieces, ground, (a, b, axis, out, len, w), spec);
        furnish_block_lids(
            pieces,
            ground,
            (a, axis, out, len, w, half),
            (canonical, k == 0),
            &bumpout_pts,
            spec,
        );
        furnish_block_lamps(
            pieces,
            ground,
            (a, axis, out, len, w, half),
            canonical,
            spec,
            occupied,
        );
        if canonical {
            furnish_block_poles(pieces, ground, (a, axis, out, len, w, half), spec, occupied);
        }
        super::bike_racks::place_on_block(pieces, ground, (a, axis, out, len, w), spec, occupied);
    }
}

fn furnish_block_ramps(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, b, axis, out, len, w): (DVec2, DVec2, DVec2, DVec2, f64, f64),
    spec: GenericSpec,
) -> Vec<DVec2> {
    let mut bumpout_pts = Vec::new();
    let tactile = tactile_paving_in(spec.year);
    for (pt, dir) in [(a + axis * 2.2, axis), (b - axis * 2.2, -axis)] {
        let kerb_pt = pt + out * w;
        if ground.canal_within(kerb_pt, CANAL_CLEAR_M) {
            continue;
        }
        let want_bumpout = bumpouts_in(spec.year)
            && w >= 2.4
            && len >= 14.0
            && hash_at(kerb_pt, SALT_BUMPOUT) < 0.35;
        let ramp_lip = if want_bumpout {
            emit_bumpout(pieces, ground, kerb_pt, -dir, -out, BUMPOUT_BLOCK_DEPTH_M);
            bumpout_pts.push(kerb_pt);
            kerb_pt + out * BUMPOUT_BLOCK_DEPTH_M
        } else {
            kerb_pt
        };
        if curb_ramps_in(spec.year) && len >= 8.0 {
            emit_ramp(pieces, ground, ramp_lip, axis, -out, tactile);
        }
    }
    bumpout_pts
}

fn furnish_block_lids(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, axis, out, len, w, half): (DVec2, DVec2, DVec2, f64, f64, f64),
    (canonical, corner_manhole): (bool, bool),
    bumpout_pts: &[DVec2],
    spec: GenericSpec,
) {
    if !sewers_in(spec.year) {
        return;
    }
    let lid_yaw = yaw(axis);
    let mut grates = vec![5.5, len - 5.5];
    if len >= 45.0 {
        grates.push(len * 0.5);
    }
    for t in grates {
        if t < 2.0 || t > len - 2.0 {
            continue;
        }
        let kerb = a + axis * t + out * w;
        let p = kerb + out * 0.35;
        if bumpout_pts.iter().any(|b| b.distance(kerb) < 3.5)
            || ground.canal_within(p, CANAL_CLEAR_M)
        {
            continue;
        }
        pieces.push(Piece::SewerLid {
            at: v3(p, ground.road(p) + PAINT_RISE),
            yaw: lid_yaw,
            grate: true,
        });
    }
    if !canonical {
        return;
    }
    if corner_manhole {
        let c = a + (out - axis) * (w + half);
        if !ground.canal_within(c, CANAL_CLEAR_M) {
            pieces.push(Piece::SewerLid {
                at: v3(c, ground.road(c) + PAINT_RISE),
                yaw: lid_yaw,
                grate: false,
            });
        }
    }
    let mut t = 18.0;
    while t <= len - 8.0 {
        let p = a + axis * t + out * (w + half);
        if !ground.canal_within(p, CANAL_CLEAR_M) {
            pieces.push(Piece::SewerLid {
                at: v3(p, ground.road(p) + PAINT_RISE),
                yaw: lid_yaw,
                grate: false,
            });
        }
        t += 36.0;
    }
}

fn furnish_block_lamps(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, axis, out, len, w, half): (DVec2, DVec2, DVec2, f64, f64, f64),
    canonical: bool,
    spec: GenericSpec,
    occupied: &mut Vec<DVec2>,
) {
    let Some(lamp_style) = lamp_style_in(spec.year) else {
        return;
    };
    let reach = if lamp_style == LampStyle::Lantern {
        0.0
    } else {
        (half as f32 * 0.35).clamp(1.2, 2.2)
    };
    let mut t = if canonical { 6.0 } else { 21.0 };
    while t <= len - 5.0 {
        let p = a + axis * t + out * (w - 0.45).max(0.4);
        if !ground.canal_within(p, CANAL_CLEAR_M) && clear_of(p, occupied, 5.0) {
            pieces.push(Piece::StreetLamp {
                at: v3(p, ground.road(p) + KERB_M as f32),
                facing: yaw(out),
                reach,
                style: lamp_style,
            });
            occupied.push(p);
        }
        t += 30.0;
    }
}

fn furnish_block_poles(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, axis, out, len, w, half): (DVec2, DVec2, DVec2, f64, f64, f64),
    spec: GenericSpec,
    occupied: &mut Vec<DVec2>,
) {
    if !utility_poles_in(spec.year, spec.style, half * 2.0) {
        return;
    }
    let concrete = spec.style.mounting() == Mounting::Horizontal
        || (spec.year >= 1970.0
            && !spec.style.green_lanes()
            && spec.style.mounting() == Mounting::Posts);
    let height = if concrete { 9.2 } else { 8.8 };
    let mut poles = Vec::<PoleCandidate>::new();
    let mut t = 21.0;
    while t <= len - 8.0 {
        let p = a + axis * t + out * (w * 0.55).max(0.5);
        if !ground.canal_within(p, CANAL_CLEAR_M) && clear_of(p, occupied, 4.5) {
            let at = v3(p, ground.road(p) + KERB_M as f32);
            pieces.push(Piece::UtilityPole {
                at,
                crossarm: yaw(out),
                height,
                concrete,
            });
            occupied.push(p);
            poles.push(PoleCandidate {
                p,
                at,
                canon_axis: axis,
                out_n: out,
                height,
            });
        }
        t += 30.0;
    }
    for pair in poles.windows(2) {
        emit_wire_bundle(pieces, &pair[0], &pair[1], pair[0].p.distance(pair[1].p));
    }
}

pub(super) fn lamp_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    reach: f32,
    style: LampStyle,
) {
    match style {
        LampStyle::Lantern => {
            let post = out.entry(LAMP_POST).or_default();
            post.prism(at - Vec3::Y * 0.5, at + Vec3::Y * 0.8, 0.10);
            post.prism(at + Vec3::Y * 0.8, at + Vec3::Y * 3.8, 0.05);
            post.cuboid(
                at + Vec3::Y * 3.8,
                Vec3::new(0.28, 0.08, 0.28),
                turn(facing),
            );
            post.cuboid(
                at + Vec3::Y * 4.24,
                Vec3::new(0.32, 0.10, 0.32),
                turn(facing),
            );
            post.prism(at + Vec3::Y * 4.28, at + Vec3::Y * 4.46, 0.04);
            out.entry(LAMP_GLOW).or_default().cuboid(
                at + Vec3::Y * 4.02,
                Vec3::new(0.26, 0.38, 0.26),
                turn(facing),
            );
        }
        LampStyle::Cobra => {
            let rot = turn(facing);
            let dir = heading(facing);
            let tip = at + Vec3::Y * 7.5 + dir * reach;
            let pole = out.entry(MAST_POLE).or_default();
            pole.prism(at - Vec3::Y * 0.5, at + Vec3::Y * 7.4, 0.07);
            pole.prism(at + Vec3::Y * 7.0, tip, 0.04);
            out.entry(POLE)
                .or_default()
                .cuboid(tip, Vec3::new(0.55, 0.14, 0.28), rot);
            out.entry(LAMP_GLOW).or_default().cuboid(
                tip - Vec3::Y * 0.075,
                Vec3::new(0.42, 0.05, 0.22),
                rot,
            );
        }
    }
}

pub(super) fn utility_pole_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    crossarm: f32,
    height: f32,
    concrete: bool,
) {
    let shaft = if concrete { CONCRETE_POLE } else { WOOD_POLE };
    let rot = turn(crossarm);
    let arm_dir = heading(crossarm);
    out.entry(shaft)
        .or_default()
        .prism(at - Vec3::Y * 0.5, at + Vec3::Y * height, 0.12);
    for drop in [0.5, 1.3] {
        let mid = at + Vec3::Y * (height - drop);
        out.entry(shaft)
            .or_default()
            .cuboid(mid, Vec3::new(1.8, 0.10, 0.12), rot);
        let brace = out.entry(POLE).or_default();
        brace.prism(mid - Vec3::Y * 0.45, mid + arm_dir * 0.45, 0.02);
        brace.prism(mid - Vec3::Y * 0.45, mid - arm_dir * 0.45, 0.02);
    }
    let insulators = out.entry(SIGN).or_default();
    for (lat, drop) in [(-0.72, 0.40), (0.72, 0.40), (0.35, 1.20)] {
        insulators.cuboid(
            at + Vec3::Y * (height - drop) + arm_dir * lat,
            Vec3::new(0.07, 0.10, 0.07),
            rot,
        );
    }
    let p = DVec2::new(f64::from(at.x), f64::from(at.z));
    if hash_at(p, SALT_TRANSFORMER) < 0.25 {
        let c = at + Vec3::Y * (height - 2.3) + arm_dir * 0.32;
        out.entry(POLE)
            .or_default()
            .prism(c - Vec3::Y * 0.375, c + Vec3::Y * 0.375, 0.22);
    }
}

fn wire_tube(b: &mut Builder, p0: Vec3, p1: Vec3, radius: f32) {
    let axis = (p1 - p0).normalize_or(Vec3::X);
    let up = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(up).normalize() * radius;
    let v = axis.cross(u).normalize() * radius;
    let pts = [
        p0 + u,
        p0 + v,
        p0 - u,
        p0 - v,
        p1 + u,
        p1 + v,
        p1 - u,
        p1 - v,
    ];
    b.add(
        &pts,
        &[
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
    );
}

/// How many straight lengths a hanging wire is drawn in, and how thick it is (m, its radius).
const WIRE_LENGTHS: usize = 4;
pub(super) const WIRE_RADIUS_M: f32 = 0.022;

/// The point `t` (0 to 1) of the way along the wire hung from `a` to `b`, where it is drawn: on
/// the straight lengths between the points of its curve.
pub(super) fn wire_point(a: Vec3, b: Vec3, sag: f32, t: f32) -> Vec3 {
    let curve = |t: f32| a.lerp(b, t) - Vec3::Y * (4.0 * sag * t * (1.0 - t));
    let n = WIRE_LENGTHS as f32;
    let from = (t * n).floor().clamp(0.0, n - 1.0);
    curve(from / n).lerp(curve((from + 1.0) / n), t * n - from)
}

pub(super) fn wire_model(out: &mut HashMap<[u8; 3], Builder>, a: Vec3, b: Vec3, sag: f32) {
    let builder = out.entry(WIRE).or_default();
    let sample = |i: usize| wire_point(a, b, sag, i as f32 / WIRE_LENGTHS as f32);
    for i in 0..WIRE_LENGTHS {
        wire_tube(builder, sample(i), sample(i + 1), WIRE_RADIUS_M);
    }
}

/// A paddock fence's height (m), and how far its posts go on into the ground.
const FENCE_M: f32 = 2.0;
const FENCE_FOOT_M: f32 = 0.3;
/// The heights (m) of its wires. A rail runs along its top.
const FENCE_WIRES_M: [f32; 5] = [0.3, 0.6, 0.95, 1.3, 1.65];

/// One bay of a paddock's fence, from the post at `a` to where the next stands at `b`.
pub(super) fn fence_model(out: &mut HashMap<[u8; 3], Builder>, [a, b]: [Vec3; 2]) {
    let up = |p: Vec3, m: f32| p + Vec3::Y * m;
    let posts = out.entry(FENCE_POST).or_default();
    posts.prism(up(a, -FENCE_FOOT_M), up(a, FENCE_M + 0.08), 0.05);
    wire_tube(posts, up(a, FENCE_M), up(b, FENCE_M), 0.03);
    let wires = out.entry(WIRE).or_default();
    for m in FENCE_WIRES_M {
        wire_tube(wires, up(a, m), up(b, m), 0.012);
    }
}

fn octagon_up(b: &mut Builder, centre: Vec3, radius: f32, yaw_rad: f32) {
    let mut pts = Vec::with_capacity(9);
    pts.push(centre);
    for i in 0..8 {
        let a = f64::from(yaw_rad) + i as f64 * (PI * 0.25);
        pts.push(centre + Vec3::new(a.cos() as f32 * radius, 0.0, (-a.sin()) as f32 * radius));
    }
    let mut tris = Vec::with_capacity(8);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let (p1, p2) = (pts[1 + i], pts[1 + j]);
        if (p1 - centre).cross(p2 - centre).y > 0.0 {
            tris.push([0, 1 + i, 1 + j]);
        } else {
            tris.push([0, 1 + j, 1 + i]);
        }
    }
    b.add(&pts, &tris);
}

pub(super) fn sewer_lid_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    yaw_rad: f32,
    grate: bool,
) {
    if !grate {
        octagon_up(out.entry(IRON_RIM).or_default(), at, 0.42, yaw_rad);
        octagon_up(
            out.entry(IRON).or_default(),
            at + Vec3::Y * 0.012,
            0.34,
            yaw_rad,
        );
        return;
    }
    let rot = turn(yaw_rad);
    let corner = |x: f32, z: f32, y: f32| at + rot * Vec3::new(x, 0.0, z) + Vec3::Y * y;
    quad_up(
        out.entry(IRON_RIM).or_default(),
        [
            corner(-0.375, -0.225, 0.0),
            corner(0.375, -0.225, 0.0),
            corner(0.375, 0.225, 0.0),
            corner(-0.375, 0.225, 0.0),
        ],
    );
    let slots = out.entry(GRATE_SLOT).or_default();
    for i in 0..4 {
        let x = -0.24 + i as f32 * 0.16;
        quad_up(
            slots,
            [
                corner(x - 0.04, -0.17, 0.012),
                corner(x + 0.04, -0.17, 0.012),
                corner(x + 0.04, 0.17, 0.012),
                corner(x - 0.04, 0.17, 0.012),
            ],
        );
    }
}

pub(super) fn curb_ramp_model(
    out: &mut HashMap<[u8; 3], Builder>,
    edge: [Vec3; 2],
    lip: [Vec3; 2],
    back: [Vec3; 2],
    tactile: bool,
) {
    let concrete = out.entry(RAMP_CONCRETE).or_default();
    quad_up(concrete, [edge[0], edge[1], lip[1], lip[0]]);
    quad_up(concrete, [lip[0], lip[1], back[1], back[0]]);
    for i in 0..2 {
        let pts = [edge[i], lip[i], lip[i] - Vec3::Y * KERB_M as f32];
        concrete.add(&pts, &[[0, 1, 2], [0, 2, 1]]);
    }
    if tactile {
        let along = (lip[1] - lip[0]).normalize_or(Vec3::X) * 0.08;
        let f0 = lip[0] + along + Vec3::Y * 0.008;
        let f1 = lip[1] - along + Vec3::Y * 0.008;
        let b0 = lip[0].lerp(back[0], 0.70) + along + Vec3::Y * 0.008;
        let b1 = lip[1].lerp(back[1], 0.70) - along + Vec3::Y * 0.008;
        quad_up(out.entry(TACTILE).or_default(), [f0, f1, b1, b0]);
    }
}

pub(super) fn bumpout_model(
    out: &mut HashMap<[u8; 3], Builder>,
    edge: [Vec3; 2],
    base: [Vec3; 2],
    rise: f32,
    planter: bool,
) {
    let top = [edge[0] + Vec3::Y * rise, edge[1] + Vec3::Y * rise];
    quad_up(
        out.entry(SIDEWALK).or_default(),
        [top[0], top[1], base[1], base[0]],
    );
    let kerb = out.entry(KERB).or_default();
    wall(kerb, [edge[0], edge[1]], rise);
    wall(kerb, [base[0] - Vec3::Y * rise, edge[0]], rise);
    wall(kerb, [edge[1], base[1] - Vec3::Y * rise], rise);
    if planter {
        let corners = [top[0], top[1], base[1], base[0]];
        let centroid = corners.iter().copied().sum::<Vec3>() * 0.25;
        let inner = corners.map(|c| c.lerp(centroid, 0.28));
        for i in 0..4 {
            wall(kerb, [inner[i], inner[(i + 1) % 4]], 0.07);
        }
        quad_up(
            out.entry(PLANTER_GREEN).or_default(),
            inner.map(|c| c + Vec3::Y * 0.07),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street_detail::{Sides, kerbs, model};

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
    }

    struct AllCanal;
    impl Ground for AllCanal {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
        fn canal_within(&self, _p: DVec2, _reach_m: f64) -> bool {
            true
        }
    }

    fn all_normals_up(b: &Builder) -> bool {
        use bevy_mesh::{Mesh, VertexAttributeValues};
        let mesh = b.mesh();
        let Some(VertexAttributeValues::Float32x3(normals)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            return false;
        };
        normals.iter().all(|n| n[1] > 0.5)
    }

    #[test]
    fn furnish_generic_places_all_five_details_and_skips_canals() {
        let k = kerbs(7.0, Sides(1 | 1 << 2), true, Style(2));
        let ew = Street {
            a: DVec2::new(-80.0, 0.0),
            b: DVec2::new(80.0, 0.0),
            half: 3.5,
            kerbs: k,
            one_way: false,
        };
        let mut pieces = Vec::new();
        let crossings = vec![CrossingSpot {
            at: DVec2::new(0.0, 0.0),
            axis: DVec2::X,
            half: 3.5,
        }];
        let spec = GenericSpec {
            year: YearCe(2026.0),
            style: Style(2),
        };
        furnish_generic(&mut pieces, &Flat, (&[ew], &[]), &crossings, spec, &|_| {
            true
        });
        assert!(pieces.iter().any(|p| matches!(p, Piece::StreetLamp { .. })));
        assert!(
            pieces
                .iter()
                .any(|p| matches!(p, Piece::UtilityPole { .. }))
        );
        assert!(pieces.iter().any(|p| matches!(p, Piece::Wire { .. })));
        assert!(pieces.iter().any(|p| matches!(p, Piece::SewerLid { .. })));
        assert!(pieces.iter().any(|p| matches!(p, Piece::CurbRamp { .. })));

        let mut wet = Vec::new();
        furnish_generic(&mut wet, &AllCanal, (&[ew], &[]), &crossings, spec, &|_| {
            true
        });
        assert!(wet.is_empty());
    }

    #[test]
    fn furnish_block_lays_lamps_poles_lids_ramps_and_respects_era() {
        let corners = [
            DVec2::new(0.0, 0.0),
            DVec2::new(60.0, 0.0),
            DVec2::new(60.0, 40.0),
            DVec2::new(0.0, 40.0),
        ];
        let mut occupied = Vec::new();
        let mut modern = Vec::new();
        furnish_block(
            &mut modern,
            &Flat,
            corners,
            [2.4; 4],
            GenericSpec {
                year: YearCe(2026.0),
                style: Style(2),
            },
            &mut occupied,
        );
        assert!(modern.iter().any(|p| matches!(p, Piece::StreetLamp { .. })));
        assert!(
            modern
                .iter()
                .any(|p| matches!(p, Piece::UtilityPole { .. }))
        );
        assert!(modern.iter().any(|p| matches!(p, Piece::Wire { .. })));
        assert!(
            modern
                .iter()
                .any(|p| matches!(p, Piece::SewerLid { grate: true, .. }))
        );
        assert!(
            modern
                .iter()
                .any(|p| matches!(p, Piece::SewerLid { grate: false, .. }))
        );
        assert!(
            modern
                .iter()
                .any(|p| matches!(p, Piece::CurbRamp { tactile: true, .. }))
        );

        let mut old = Vec::new();
        furnish_block(
            &mut old,
            &Flat,
            corners,
            [2.6; 4],
            GenericSpec {
                year: YearCe(1857.0),
                style: Style(0),
            },
            &mut Vec::new(),
        );
        assert!(old.iter().any(|p| matches!(
            p,
            Piece::StreetLamp {
                style: LampStyle::Lantern,
                ..
            }
        )));
        assert!(!old.iter().any(|p| matches!(p, Piece::UtilityPole { .. })));
        assert!(!old.iter().any(|p| matches!(p, Piece::CurbRamp { .. })));
        assert!(!old.iter().any(|p| matches!(p, Piece::Bumpout { .. })));
    }

    #[test]
    fn generic_models_build_with_upward_horizontal_faces() {
        let pieces = vec![
            Piece::StreetLamp {
                at: Vec3::ZERO,
                facing: 0.0,
                reach: 0.0,
                style: LampStyle::Lantern,
            },
            Piece::StreetLamp {
                at: Vec3::new(10.0, 0.0, 0.0),
                facing: 0.0,
                reach: 1.6,
                style: LampStyle::Cobra,
            },
            Piece::UtilityPole {
                at: Vec3::new(20.0, 0.0, 0.0),
                crossarm: 0.0,
                height: 8.8,
                concrete: false,
            },
            Piece::Wire {
                a: Vec3::new(20.0, 8.4, 0.0),
                b: Vec3::new(50.0, 8.4, 0.0),
                sag: 0.5,
            },
            Piece::SewerLid {
                at: Vec3::new(5.0, 0.04, 0.0),
                yaw: 0.0,
                grate: false,
            },
            Piece::SewerLid {
                at: Vec3::new(7.0, 0.04, 0.0),
                yaw: 0.3,
                grate: true,
            },
            Piece::CurbRamp {
                edge: [Vec3::new(0.0, 0.02, 4.0), Vec3::new(1.6, 0.02, 4.0)],
                lip: [Vec3::new(0.0, 0.16, 4.45), Vec3::new(1.6, 0.16, 4.45)],
                back: [Vec3::new(0.0, 0.16, 5.1), Vec3::new(1.6, 0.16, 5.1)],
                tactile: true,
            },
            Piece::Bumpout {
                edge: [Vec3::new(4.0, 0.0, 4.0), Vec3::new(8.0, 0.0, 4.0)],
                base: [Vec3::new(3.0, 0.15, 5.35), Vec3::new(9.0, 0.15, 5.35)],
                rise: 0.15,
                planter: true,
            },
        ];
        let meshes = model(&pieces, DVec2::ZERO);
        for c in [
            LAMP_POST,
            LAMP_GLOW,
            MAST_POLE,
            WOOD_POLE,
            WIRE,
            IRON_RIM,
            IRON,
            GRATE_SLOT,
            RAMP_CONCRETE,
            TACTILE,
            SIDEWALK,
            KERB,
            PLANTER_GREEN,
        ] {
            assert!(!meshes[&c].is_empty(), "{c:?}");
        }
        for c in [IRON_RIM, IRON, GRATE_SLOT, TACTILE, SIDEWALK, PLANTER_GREEN] {
            assert!(all_normals_up(&meshes[&c]), "{c:?}");
        }
    }
}
