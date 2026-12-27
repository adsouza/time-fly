//! A chosen city's plan (documented sites of [`CITY_HA`](crate::settlement::params::CITY_HA) or more; every
//! one in the shipped table is Harappan): the plan of Mohenjo-daro and Harappa, scaled to the
//! site's building count (Marshall 1931; Mackay 1938; Jansen 1993; Kenoyer 1998).
//!
//! - **The citadel** stands to the west: a mound of mud brick behind a baked-brick revetment,
//!   about 12 m above the plain at Mohenjo-daro ([`FORM_MOUND`], [`MOUND_HEIGHT_M`]), its long
//!   side north to south. A street runs up its middle with the great buildings on it: the
//!   Great Bath round its court, the Great Hall (the "granary") on its brick podium across the
//!   street, the long "college" and the pillared hall, then houses. The shell seats every
//!   building whose footprint lies on the mound on the mound's top.
//! - **The lower town** lies east of it across an open strip: superblocks on main streets near
//!   the cardinal directions, the north–south ones every other one broad ("First Street", about
//!   10 m), blocks of uneven size. Inside a block, lanes 1.8–3 m wide split it unevenly into
//!   pieces, so lanes jog and meet in T-junctions, and the pieces are split again into houses
//!   wall to wall, each on a lane or a street. Big houses are courtyard houses, small ones
//!   single blocks, one storey or two, of every size. A house's door faces a lane where it has
//!   one, so the main streets show nearly blank walls, as they did.
//! - **Outline:** superblocks are taken nearest the lower town's centre first, by a distance
//!   scaled by two slow waves, and the last one only in part, so the edge is ragged.
//!
//! Like every layout it reads no ground and is a pure function of the site.

use crate::settlement::Site;
use crate::settlement::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_MOUND, FieldPatch, Layout,
    MATERIAL_BAKED_BRICK, OrientedRect, Path,
};
use crate::settlement::sites::seed_unit_at;
use std::f64::consts::{FRAC_PI_2, PI};

/// The fewest buildings a city's plan needs; a smaller "city" takes the town grid.
pub const CITY_MIN_BUILDINGS: u32 = 600;
/// The citadel mound's height (m) above the ground it stands on.
pub const MOUND_HEIGHT_M: f32 = 11.0;
/// The citadel mound (m, east–west and north–south) at Mohenjo-daro's building count
/// ([`REFERENCE_BUILDINGS`]); smaller and larger cities scale it by the root of theirs.
const MOUND_M: [f64; 2] = [200.0, 400.0];
const REFERENCE_BUILDINGS: f64 = 7_200.0;
/// Buildings keep this far (m) inside the mound's edge, clear of its battered revetment.
pub const MOUND_EDGE_M: f64 = 10.0;
/// The open strip (m) between the citadel and the lower town.
const CITADEL_GAP_M: f64 = 160.0;
/// The citadel's street, and the gap between the great buildings along it (m).
const CITADEL_STREET_M: f64 = 7.0;
const CITADEL_SPACING_M: f64 = 4.0;
/// The citadel lies this share of the lower town's north–south extent north of its middle.
const CITADEL_NORTH: f64 = 0.12;
/// The most of a city's buildings the citadel holds.
const CITADEL_SHARE: usize = 8;
/// The citadel's great buildings: east–west and north–south extent, height (m) and form, from
/// north to south: the Great Bath's building, the Great Hall, the college and the pillared hall.
const CITADEL_HALLS: [(f64, f64, f32, bool); 4] = [
    (33.0, 55.0, 6.5, true),
    (27.0, 50.0, 8.0, false),
    (24.0, 70.0, 7.0, true),
    (27.0, 27.0, 6.0, false),
];
/// A superblock's east–west and north–south sides (m), each ± [`BLOCK_JITTER`] by its column
/// or row.
const BLOCK_M: [f64; 2] = [200.0, 260.0];
const BLOCK_JITTER: f64 = 0.15;
/// Main streets: the broad north–south ones (every other one) and the rest (m).
const BROAD_STREET_M: f64 = 10.0;
const STREET_M: f64 = 6.0;
/// Lanes inside a block (m).
const LANE_M: [f64; 2] = [1.8, 3.0];
/// Houses: the shortest side (m).
const HOUSE_MIN_M: f64 = 7.0;

/// How finely a block is divided: the size above which a piece is split by a lane, and the
/// longest side before a house is split, each drawn per piece or house in its range (m).
struct Grain {
    lane_piece_m: [f64; 2],
    house_max_m: [f64; 2],
}

/// The lower town's houses, and the citadel's larger ones.
const TOWN_GRAIN: Grain = Grain {
    lane_piece_m: [34.0, 58.0],
    house_max_m: [13.0, 26.0],
};
const CITADEL_GRAIN: Grain = Grain {
    lane_piece_m: [45.0, 70.0],
    house_max_m: [18.0, 30.0],
};
/// Neighbouring houses stand this far (m) apart, wall to wall, each set this far in.
const PARTY_GAP_M: f64 = 0.25;
/// A house this large (m², both sides at least [`COURTYARD_SIDE_M`]) is built round a court.
const COURTYARD_AREA_M2: f64 = 170.0;
const COURTYARD_SIDE_M: f64 = 11.0;
/// Heights (m): courtyard houses (two storeys from 5.5 m) and single blocks.
const COURTYARD_HEIGHT_M: [f32; 2] = [4.0, 7.5];
const HOUSE_HEIGHT_M: [f32; 2] = [3.2, 5.8];
/// The share of house plots left open (yards, wells, waste ground).
const EMPTY_SHARE: f64 = 0.04;
/// The largest turn of the whole plan off the cardinal directions (radians).
const MAX_YAW: f64 = 0.035;
/// The depth of each wave in the lower town's outline (a share of its radius).
const LOBE_DEPTH: f64 = 0.1;

const STREAM_CITY: u32 = 40;

/// A run of the site's seed stream.
struct Draws {
    seed: u32,
    stream: u32,
    k: u64,
}

impl Draws {
    fn next(&mut self) -> f64 {
        self.k += 1;
        seed_unit_at(self.seed, self.stream, self.k)
    }

    fn range(&mut self, [lo, hi]: [f64; 2]) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

/// A side of a [`Piece`] on a way: a lane or a main street, and its width (m).
#[derive(Copy, Clone, Debug)]
struct Way {
    lane: bool,
    width_m: f64,
}

/// A rectangle in the plan's own axes (u east, v south), and which of its sides lie on a lane
/// or street (west, east, north, south; `None` a party wall).
#[derive(Copy, Clone, Debug)]
struct Piece {
    lo: [f64; 2],
    hi: [f64; 2],
    open: [Option<Way>; 4],
}

const WEST: usize = 0;
const EAST: usize = 1;
const NORTH: usize = 2;
const SOUTH: usize = 3;

impl Piece {
    fn size(&self) -> [f64; 2] {
        [self.hi[0] - self.lo[0], self.hi[1] - self.lo[1]]
    }

    /// Split across axis `axis` (0: a line of constant u) at `at`, leaving `gap` between the
    /// halves; a lane between them opens their new sides.
    fn split(&self, axis: usize, at: f64, gap: f64, lane: bool) -> (Piece, Piece) {
        let side = lane.then_some(Way {
            lane: true,
            width_m: gap,
        });
        let (mut a, mut b) = (*self, *self);
        a.hi[axis] = at - gap / 2.0;
        b.lo[axis] = at + gap / 2.0;
        // The low half's high side, and the high half's low side.
        let (hi_side, lo_side) = if axis == 0 {
            (EAST, WEST)
        } else {
            (SOUTH, NORTH)
        };
        a.open[hi_side] = side;
        b.open[lo_side] = side;
        (a, b)
    }
}

/// A plot to build on: its piece and its door's side.
struct Plot {
    piece: Piece,
    door: usize,
}

/// Splits `piece` with lanes until no piece is larger than a threshold drawn per piece, pushing
/// the lanes to `lanes` and the pieces to `out`. A lane runs across its piece from the middle of
/// the way at one end to the middle of the way at the other, and only where one of those ends
/// is a way, so every lane joins the network.
fn lane_pieces(
    piece: Piece,
    grain: &Grain,
    d: &mut Draws,
    lanes: &mut Vec<Path>,
    out: &mut Vec<Piece>,
) {
    let size = piece.size();
    let limit = d.range(grain.lane_piece_m);
    // A split across `axis` runs its lane along the other axis, between that axis's two sides.
    let ends = |axis: usize| {
        if axis == 0 {
            (NORTH, SOUTH)
        } else {
            (WEST, EAST)
        }
    };
    let joins = |axis: usize| {
        let (a, b) = ends(axis);
        piece.open[a].is_some() || piece.open[b].is_some()
    };
    let long = if size[0] >= size[1] { 0 } else { 1 };
    let Some(axis) = [long, 1 - long]
        .into_iter()
        .find(|&a| size[a] > limit && joins(a))
    else {
        out.push(piece);
        return;
    };
    let width = d.range(LANE_M);
    let at = piece.lo[axis] + size[axis] * d.range([0.35, 0.65]);
    let other = 1 - axis;
    let (lo_side, hi_side) = ends(axis);
    let half = |side: usize| piece.open[side].map_or(0.0, |w| w.width_m / 2.0);
    let mut line = [[0.0; 2]; 2];
    line[0][axis] = at;
    line[1][axis] = at;
    line[0][other] = piece.lo[other] - half(lo_side);
    line[1][other] = piece.hi[other] + half(hi_side);
    lanes.push(Path {
        points: line.to_vec(),
        width_m: width,
    });
    let (a, b) = piece.split(axis, at, width, true);
    lane_pieces(a, grain, d, lanes, out);
    lane_pieces(b, grain, d, lanes, out);
}

/// Splits `piece` into house plots wall to wall, each keeping a side on a lane or street.
fn house_plots(piece: Piece, grain: &Grain, d: &mut Draws, out: &mut Vec<Plot>) {
    if piece.open.iter().all(Option::is_none) {
        return;
    }
    let size = piece.size();
    let largest = d.range(grain.house_max_m);
    // A split across u keeps both halves open only if the north or south side is; across v,
    // the west or east.
    let can = [
        piece.open[NORTH].is_some() || piece.open[SOUTH].is_some(),
        piece.open[WEST].is_some() || piece.open[EAST].is_some(),
    ];
    let long = if size[0] >= size[1] { 0 } else { 1 };
    let axis = [long, 1 - long]
        .into_iter()
        .find(|&a| can[a] && size[a] > largest && size[a] >= 2.0 * HOUSE_MIN_M);
    match axis {
        Some(axis) => {
            let span = size[axis];
            let share = d.range([0.3, 0.7]);
            let at = piece.lo[axis] + (span * share).clamp(HOUSE_MIN_M, span - HOUSE_MIN_M);
            let (a, b) = piece.split(axis, at, 0.0, false);
            house_plots(a, grain, d, out);
            house_plots(b, grain, d, out);
        }
        None => {
            // The door on a lane where there is one, else on a street; ties by the draw.
            let pick = d.next();
            let mut sides: Vec<usize> = (0..4)
                .filter(|&s| piece.open[s].is_some_and(|w| w.lane))
                .collect();
            if sides.is_empty() {
                sides = (0..4).filter(|&s| piece.open[s].is_some()).collect();
            }
            let door = sides[((pick * sides.len() as f64) as usize).min(sides.len() - 1)];
            out.push(Plot { piece, door });
        }
    }
}

/// `piece` divided by lanes and into houses at `grain`: the houses (each with its key for the
/// outline, by `key`) with their door spurs, and the lanes.
fn build(
    piece: Piece,
    grain: &Grain,
    d: &mut Draws,
    key: &dyn Fn([f64; 2]) -> f64,
) -> (Vec<(f64, Building, Path)>, Vec<Path>) {
    let mut pieces = Vec::new();
    let mut lanes = Vec::new();
    lane_pieces(piece, grain, d, &mut lanes, &mut pieces);
    let mut plots = Vec::new();
    for p in pieces {
        house_plots(p, grain, d, &mut plots);
    }
    let houses = plots
        .iter()
        .filter_map(|plot| {
            let empty = d.next() < EMPTY_SHARE;
            let (b, spur) = house(plot, d);
            (!empty).then(|| (key(b.footprint.centre), b, spur))
        })
        .collect();
    (houses, lanes)
}

/// The building on `plot`, its door turned to the plot's door side (the forms' doors are on
/// their +z side), and the spur from its door to the middle of the lane or street there.
fn house(plot: &Plot, d: &mut Draws) -> (Building, Path) {
    let p = plot.piece;
    let lo = [p.lo[0] + PARTY_GAP_M, p.lo[1] + PARTY_GAP_M];
    let hi = [p.hi[0] - PARTY_GAP_M, p.hi[1] - PARTY_GAP_M];
    let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let courtyard = w * h >= COURTYARD_AREA_M2 && w.min(h) >= COURTYARD_SIDE_M;
    let height = draw_height(courtyard, d);
    // The turn that brings the form's +z to the door side, and its half sides along the
    // form's own x and z.
    let (turn, half, door, out) = match plot.door {
        SOUTH => (0.0, [w / 2.0, h / 2.0], [centre[0], hi[1]], [0.0, 1.0]),
        NORTH => (PI, [w / 2.0, h / 2.0], [centre[0], lo[1]], [0.0, -1.0]),
        EAST => (
            FRAC_PI_2,
            [h / 2.0, w / 2.0],
            [hi[0], centre[1]],
            [1.0, 0.0],
        ),
        _ => (
            -FRAC_PI_2,
            [h / 2.0, w / 2.0],
            [lo[0], centre[1]],
            [-1.0, 0.0],
        ),
    };
    let reach = p.open[plot.door].map_or(0.0, |w| w.width_m / 2.0) + PARTY_GAP_M;
    let end = [door[0] + out[0] * reach, door[1] + out[1] * reach];
    (
        Building {
            footprint: OrientedRect {
                centre,
                half,
                yaw: turn,
            },
            height_m: height,
            form: if courtyard {
                FORM_COURTYARD_HOUSE
            } else {
                FORM_HOUSE
            },
            material: MATERIAL_BAKED_BRICK,
        },
        Path {
            points: vec![door, end],
            width_m: 1.2,
        },
    )
}

/// A house's height: a courtyard house's or a single block's range, by the draw.
fn draw_height(courtyard: bool, d: &mut Draws) -> f32 {
    let [lo, hi] = if courtyard {
        COURTYARD_HEIGHT_M
    } else {
        HOUSE_HEIGHT_M
    };
    lo + (hi - lo) * d.next() as f32
}

/// The lower town of `houses` houses (module docs), east of u = 0: its houses and paths, the
/// spine's u and its north–south span.
fn lower_town(
    site: &Site,
    houses: usize,
    d: &mut Draws,
) -> (Vec<Building>, Vec<Path>, f64, [f64; 2]) {
    let need_area = houses as f64 * 300.0 * 1.2;
    let cols = (need_area.sqrt() / BLOCK_M[0]).ceil() as usize + 3;
    let rows = (need_area.sqrt() / BLOCK_M[1]).ceil() as usize + 3;
    // Column c's west street lies from col_u[c] to col_u[c] + street_w[c], its block from
    // there to col_u[c + 1]; the last column's east street is an ordinary one.
    let mut col_u = vec![0.0];
    let mut street_w = Vec::new();
    for c in 0..cols {
        let sw = if c % 2 == 1 { BROAD_STREET_M } else { STREET_M };
        street_w.push(sw);
        let start = col_u[c] + sw;
        col_u.push(start + BLOCK_M[0] * (1.0 + BLOCK_JITTER * (2.0 * d.next() - 1.0)));
    }
    street_w.push(STREET_M);
    // Row r's north street lies from row_v[r] to row_v[r] + STREET_M, its block from there to
    // row_v[r + 1].
    let mut row_v = vec![0.0];
    for r in 0..rows {
        row_v
            .push(row_v[r] + STREET_M + BLOCK_M[1] * (1.0 + BLOCK_JITTER * (2.0 * d.next() - 1.0)));
    }
    let street = |width_m: f64| {
        Some(Way {
            lane: false,
            width_m,
        })
    };
    let block = |c: usize, r: usize| Piece {
        lo: [col_u[c] + street_w[c], row_v[r] + STREET_M],
        hi: [col_u[c + 1], row_v[r + 1]],
        open: [
            street(street_w[c]),
            street(street_w[c + 1]),
            street(STREET_M),
            street(STREET_M),
        ],
    };
    let centre = [col_u[cols] / 2.0, row_v[rows] / 2.0];
    let lobes: [(f64, f64, f64); 2] =
        [2.0, 3.0].map(|m| (m, LOBE_DEPTH * d.next(), 2.0 * PI * d.next()));
    let key = |p: [f64; 2]| {
        let (du, dv) = (
            p[0] - centre[0],
            (p[1] - centre[1]) * BLOCK_M[0] / BLOCK_M[1],
        );
        let a = dv.atan2(du);
        let wave: f64 = lobes
            .iter()
            .map(|&(m, depth, phase)| depth * (m * a - phase).cos())
            .sum();
        du.hypot(dv) * (1.0 + wave)
    };
    let mut order: Vec<(f64, usize, usize)> = (0..cols)
        .flat_map(|c| (0..rows).map(move |r| (c, r)))
        .map(|(c, r)| {
            let b = block(c, r);
            let mid = [(b.lo[0] + b.hi[0]) / 2.0, (b.lo[1] + b.hi[1]) / 2.0];
            (key(mid), c, r)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut used: Vec<(usize, usize)> = Vec::new();
    let mut buildings = Vec::with_capacity(houses);
    let mut paths = Vec::new();
    for &(_, c, r) in &order {
        if buildings.len() >= houses {
            break;
        }
        let mut bd = Draws {
            seed: site.seed,
            stream: STREAM_CITY + 1 + (c * 64 + r) as u32,
            k: 0,
        };
        let (mut built, lanes) = build(block(c, r), &TOWN_GRAIN, &mut bd, &key);
        // The last block only in part: its houses nearest the centre.
        let room = houses - buildings.len();
        if built.len() > room {
            built.sort_by(|a, b| a.0.total_cmp(&b.0));
            built.truncate(room);
        }
        used.push((c, r));
        paths.extend(lanes);
        for (_, b, spur) in built {
            buildings.push(b);
            paths.push(spur);
        }
    }
    // The main streets: each line between used blocks runs the length of the blocks beside
    // it; the spine (the broad street nearest the town's middle) runs the town's whole length,
    // and every east–west street reaches it.
    let spine_c = (1..cols)
        .filter(|c| c % 2 == 1)
        .min_by(|&a, &b| {
            (col_u[a] - centre[0])
                .abs()
                .total_cmp(&(col_u[b] - centre[0]).abs())
        })
        .unwrap_or(1);
    let spine_u = col_u[spine_c] + street_w[spine_c] / 2.0;
    let row_span = |r: usize| [row_v[r], row_v[r + 1] + STREET_M];
    let mut v_span = [f64::MAX, f64::MIN];
    for &(_, r) in &used {
        let [a, b] = row_span(r);
        v_span = [v_span[0].min(a), v_span[1].max(b)];
    }
    for c in 0..=cols {
        let u = col_u[c] + street_w[c] / 2.0;
        let mut span = if c == spine_c {
            v_span
        } else {
            [f64::MAX, f64::MIN]
        };
        for &(bc, r) in &used {
            if bc + 1 == c || bc == c {
                let [a, b] = row_span(r);
                span = [span[0].min(a), span[1].max(b)];
            }
        }
        if span[0] < span[1] {
            paths.push(Path {
                points: vec![[u, span[0]], [u, span[1]]],
                width_m: street_w[c],
            });
        }
    }
    for (r, &north) in row_v.iter().enumerate() {
        let v = north + STREET_M / 2.0;
        let mut span = [spine_u, spine_u];
        let mut any = false;
        for &(c, br) in &used {
            if br + 1 == r || br == r {
                any = true;
                span = [
                    span[0].min(col_u[c]),
                    span[1].max(col_u[c + 1] + street_w[c + 1]),
                ];
            }
        }
        if any {
            paths.push(Path {
                points: vec![[span[0], v], [span[1], v]],
                width_m: STREET_M,
            });
        }
    }
    (buildings, paths, spine_u, v_span)
}

/// A chosen city's layout (module docs): `n` buildings, the mound, the citadel's buildings and
/// the lower town's houses.
pub fn city(site: &Site, n: usize) -> Layout {
    let mut d = Draws {
        seed: site.seed,
        stream: STREAM_CITY,
        k: 0,
    };
    let yaw = (2.0 * d.next() - 1.0) * MAX_YAW;
    let scale = (n as f64 / REFERENCE_BUILDINGS).sqrt().clamp(0.45, 1.25);

    // The citadel first, in its own frame (the mound's centre at the origin), so the lower
    // town knows how many houses are left; then both are placed.
    let mound = [MOUND_M[0] * scale, MOUND_M[1] * scale];
    let inner = [mound[0] / 2.0 - MOUND_EDGE_M, mound[1] / 2.0 - MOUND_EDGE_M];
    let mut citadel: Vec<Building> = vec![Building {
        footprint: OrientedRect {
            centre: [0.0, 0.0],
            half: [mound[0] / 2.0, mound[1] / 2.0],
            yaw: 0.0,
        },
        height_m: MOUND_HEIGHT_M,
        form: FORM_MOUND,
        material: MATERIAL_BAKED_BRICK,
    }];
    let mut citadel_paths = vec![Path {
        points: vec![[0.0, -inner[1]], [0.0, inner[1]]],
        width_m: CITADEL_STREET_M,
    }];
    let face = CITADEL_STREET_M / 2.0;
    let side_w = inner[0] - face;
    // The great buildings along the street from the north, alternating east and west, doors
    // on the street; then each side's rest divided into houses.
    let mut next_v = [-inner[1], -inner[1]];
    for (k, &(w, l, height, courtyard)) in CITADEL_HALLS.iter().enumerate() {
        let side = k % 2;
        let w = w.min(side_w);
        if next_v[side] + l > inner[1] {
            continue;
        }
        let dir = if side == 0 { 1.0 } else { -1.0 };
        let cv = next_v[side] + l / 2.0;
        next_v[side] += l + CITADEL_SPACING_M;
        citadel.push(Building {
            footprint: OrientedRect {
                centre: [dir * (face + w / 2.0), cv],
                half: [l / 2.0, w / 2.0],
                // East side's doors face west, the west side's east.
                yaw: if side == 0 { -FRAC_PI_2 } else { FRAC_PI_2 },
            },
            height_m: height,
            form: if courtyard {
                FORM_COURTYARD_HOUSE
            } else {
                FORM_HOUSE
            },
            material: MATERIAL_BAKED_BRICK,
        });
        citadel_paths.push(Path {
            points: vec![[dir * face, cv], [0.0, cv]],
            width_m: 1.5,
        });
    }
    let on_street = Some(Way {
        lane: false,
        width_m: CITADEL_STREET_M,
    });
    let mut cd = Draws {
        seed: site.seed,
        stream: STREAM_CITY + 1 + 64 * 64,
        k: 0,
    };
    let room = (n / CITADEL_SHARE).saturating_sub(citadel.len());
    let mut rest: Vec<(f64, Building, Path)> = Vec::new();
    for (side, &v0) in next_v.iter().enumerate() {
        if v0 + 2.0 * HOUSE_MIN_M > inner[1] {
            continue;
        }
        let piece = if side == 0 {
            Piece {
                lo: [face, v0],
                hi: [inner[0], inner[1]],
                open: [on_street, None, None, None],
            }
        } else {
            Piece {
                lo: [-inner[0], v0],
                hi: [-face, inner[1]],
                open: [None, on_street, None, None],
            }
        };
        let (built, lanes) = build(piece, &CITADEL_GRAIN, &mut cd, &|p| p[0].abs());
        rest.extend(built);
        citadel_paths.extend(lanes);
    }
    // Keep those nearest the street when the citadel's share runs out.
    rest.sort_by(|a, b| a.0.total_cmp(&b.0));
    rest.truncate(room);
    for (_, b, spur) in rest {
        citadel.push(b);
        citadel_paths.push(spur);
    }

    let (town, town_paths, spine_u, v_span) = lower_town(site, n - citadel.len(), &mut d);
    // The town's extent; the citadel west of it across the strip, a little north of its middle.
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for b in &town {
        for [x, z] in b.footprint.corners() {
            lo = [lo[0].min(x), lo[1].min(z)];
            hi = [hi[0].max(x), hi[1].max(z)];
        }
    }
    let mound_at = [
        lo[0] - CITADEL_GAP_M - mound[0] / 2.0,
        (lo[1] + hi[1]) / 2.0 - CITADEL_NORTH * (hi[1] - lo[1]),
    ];
    let mut buildings = town;
    let mut paths = town_paths;
    for mut b in citadel {
        b.footprint.centre = [
            b.footprint.centre[0] + mound_at[0],
            b.footprint.centre[1] + mound_at[1],
        ];
        buildings.push(b);
    }
    for mut p in citadel_paths {
        for q in &mut p.points {
            *q = [q[0] + mound_at[0], q[1] + mound_at[1]];
        }
        paths.push(p);
    }
    // The way from the citadel's street, down its foot, across the strip and along the
    // east–west street nearest the mound's middle to the spine.
    let way_v = mound_at[1].clamp(v_span[0], v_span[1]);
    paths.push(Path {
        points: vec![mound_at, [mound_at[0], way_v], [spine_u, way_v]],
        width_m: STREET_M,
    });

    // Centre the plan on the site, then turn it.
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for b in &buildings {
        for [x, z] in b.footprint.corners() {
            lo = [lo[0].min(x), lo[1].min(z)];
            hi = [hi[0].max(x), hi[1].max(z)];
        }
    }
    let shift = [-(lo[0] + hi[0]) / 2.0, -(lo[1] + hi[1]) / 2.0];
    let (s, c) = yaw.sin_cos();
    let place = |p: [f64; 2]| {
        let (u, v) = (p[0] + shift[0], p[1] + shift[1]);
        [u * c + v * s, -u * s + v * c]
    };
    for b in &mut buildings {
        b.footprint.centre = place(b.footprint.centre);
        b.footprint.yaw += yaw;
    }
    for p in &mut paths {
        for q in &mut p.points {
            *q = place(*q);
        }
    }
    let extent = buildings
        .iter()
        .flat_map(|b| b.footprint.corners())
        .map(|[x, z]| x.hypot(z))
        .fold(0.0, f64::max);
    let fields = if site.farming {
        crate::settlement::layout::fields(site, extent + 40.0)
    } else {
        Vec::<FieldPatch>::new()
    };
    Layout {
        wholes: vec![],
        buildings,
        paths,
        fields,
        landing: None,
        masses: Vec::new(),
        playgrounds: Vec::new(),
        grounds: Vec::new(),
        hard_standing: Vec::new(),
        street_blocks: Vec::new(),
    }
}

/// Whether `b` stands on the mound `mound` (its footprint's centre within the mound's), so
/// the shell seats it on the mound's top.
pub fn stands_on(mound: &Building, b: &Building) -> bool {
    mound.form == FORM_MOUND
        && b.form != FORM_MOUND
        && mound
            .footprint
            .contains(b.footprint.centre[0], b.footprint.centre[1], 0.0)
}
