//! Vessel geometry, generated in code from a type's kit ([`super::kits`], M5 plan Tasks 13 and
//! 20): the hull from its form (a planked or reed hull swept up at the ends, a square-ended junk,
//! a round quffa), the spars, cabins, deckhouses, funnels and paddle wheels as boxes and prisms,
//! and each mast's sail (square, battened lug, lateen) about the mast's axis, so the shell can
//! sway it. Every timber is laid along its grain as it is built ([`super::timber`]).
//!
//! Local axes: `+x` toward the prow, `+y` up, `+z` to starboard; the waterline's centre at the
//! origin. Every part keeps within the hull's `±length / 2` and `±beam / 2` (a steering oar, a
//! yard or a shield may reach a little past the sides, and a carved head past the stem, as the
//! real ones did), and the hull reaches the draft below the water. Faces are flat-shaded, every triangle its own vertices.

use crate::prelude::*;
use bevy_mesh::Indices;
use timefly_core::maritime::Hull;
use timefly_geom::Builder;
use timefly_geom::lettering::{length, pieces};
use timefly_texgen::wood::Wood;

use super::cruise;
use super::kits::{Coat, DeckDetail, Ends, HullForm, HullName, Rig, VesselKit};
use super::longship;
use super::timber::{Part, SPAR, Timber};

/// Rings along a long hull, stern to prow.
const HULL_RINGS: usize = 24;
/// Segments round a round hull, and its rings from the keel to the rim.
const BOWL_SIDES: usize = 16;
const BOWL_RINGS: usize = 3;
/// The share of the half-length, fore and aft of amidships, that the rowers' benches take up.
pub const OARED_SHARE: f32 = 0.55;

/// The hull's half-beam at `u` (−1 stern, 1 prow) as a share of the half-beam: full amidships,
/// drawing in toward the ends to `form.end_share`.
pub fn half_beam_share(form: &HullForm, u: f32) -> f32 {
    let [fineness, least] = form
        .stern
        .filter(|_| u < 0.0)
        .unwrap_or([form.fineness, form.end_share]);
    (1.0 - u.abs().powf(fineness)).max(0.0).sqrt().max(least)
}

/// The sheer (the hull's top edge) at `u` above the waterline (m): the deck amidships, rising
/// toward the prow and the stern by the form's rises.
pub fn sheer_m(form: &HullForm, u: f32) -> f32 {
    let rise = if u >= 0.0 {
        form.prow_rise_m
    } else {
        form.stern_rise_m
    };
    form.deck_m + rise * u.abs().powf(form.rise_power)
}

/// The bottom at `u` (m): flat at the draft amidships, curving up toward the waterline past
/// `form.flat_to` of the half-length, and on up after the sheer where the form has posts.
pub fn bottom_m(form: &HullForm, u: f32, draft: f32) -> f32 {
    let t = ((u.abs() - form.flat_to) / (1.0 - form.flat_to).max(1e-3)).clamp(0.0, 1.0);
    let foot = 0.3 * form.deck_m.min(1.0);
    let sweep = form.posts_m.map_or(0.0, |depth| {
        let climb = sheer_m(form, u.signum()) - depth - foot;
        climb.max(0.0) * u.abs().powf(form.rise_power)
    });
    -draft + (draft + foot) * t * t + sweep
}

/// The rail at `u` on `side` (−1 port, 1 starboard) of `h`, and the way down the planking from
/// it.
pub fn side_at(h: &Hull, form: &HullForm, u: f32, side: f32) -> (Vec3, Vec3) {
    let x = u * h.length_m as f32 / 2.0;
    let w = side * h.beam_m as f32 / 2.0 * half_beam_share(form, u);
    let rail = Vec3::new(x, sheer_m(form, u), w);
    let chine = Vec3::new(x, bottom_m(form, u, h.draft_m as f32), w * form.chine);
    (rail, (chine - rail).normalize_or(Vec3::NEG_Y))
}

/// A hull: its sides and bottom, and the deck (or the floor) in it.
#[derive(Default)]
pub struct Shell {
    pub skin: Part,
    pub deck: Part,
}

/// The hull (module docs).
pub fn hull(hull: &Hull, form: &HullForm) -> Shell {
    match form.ends {
        Ends::Round => bowl(hull, form),
        Ends::Pointed | Ends::Square => long_hull(hull, form),
    }
}

/// A long hull: rings of four points (port sheer, port chine, starboard chine, starboard sheer)
/// from stern to prow, joined into the two sides and the bottom, closed at square ends by a
/// transom, with a deck between the sheers where they run level. Drawn two-sided. Its strakes
/// keep their width and follow the sheer, the lowest running out along the chine; the bottom's
/// and the deck's planks run fore and aft.
fn long_hull(hull: &Hull, form: &HullForm) -> Shell {
    let mut shell = Shell::default();
    let (half_l, half_b, draft) = (
        hull.length_m as f32 / 2.0,
        hull.beam_m as f32 / 2.0,
        hull.draft_m as f32,
    );
    let ring_u = |k: usize| {
        let u = -1.0 + 2.0 * k as f32 / HULL_RINGS as f32;
        // Closer together toward posts, which curve the most there.
        match form.posts_m {
            Some(_) => u * (1.5 - 0.5 * u * u),
            None => u,
        }
    };
    let mut points = Vec::new();
    for k in 0..=HULL_RINGS {
        let u = ring_u(k);
        let x = u * half_l;
        let w = half_b * half_beam_share(form, u);
        let (top, bottom) = (sheer_m(form, u), bottom_m(form, u, draft));
        points.extend([
            Vec3::new(x, top, -w),
            Vec3::new(x, bottom, -w * form.chine),
            Vec3::new(x, bottom, w * form.chine),
            Vec3::new(x, top, w),
        ]);
    }
    // How far each ring lies along the sheer.
    let mut along = vec![0.0];
    for k in 0..HULL_RINGS {
        along.push(along[k] + points[4 * k].distance(points[4 * k + 4]));
    }
    let on_side = |i: usize| {
        let sheer = if i % 4 < 2 { i - i % 4 } else { i - i % 4 + 3 };
        Vec2::new(along[i / 4], points[i].distance(points[sheer]))
    };
    let on_transom = |i: usize| Vec2::new(points[i].z, points[4 * (i / 4)].y - points[i].y);
    let (mut tris, mut laid) = (Vec::new(), Vec::new());
    let mut bottom = Vec::new();
    for k in 0..HULL_RINGS {
        let (a, c) = (4 * k, 4 * (k + 1));
        for s in 0..3 {
            for t in [[a + s, c + s, c + s + 1], [a + s, c + s + 1, a + s + 1]] {
                if s == 1 {
                    bottom.push(t);
                } else {
                    tris.push(t);
                    laid.push(t.map(on_side));
                }
            }
        }
    }
    if form.ends == Ends::Square || form.end_share > 0.0 {
        for a in [0, 4 * HULL_RINGS] {
            for t in [[a, a + 1, a + 2], [a, a + 2, a + 3]] {
                tris.push(t);
                laid.push(t.map(on_transom));
            }
        }
    }
    shell.skin.add(&points, &tris, &laid);
    // The bottom lies a hair inside the sides, so that the chine shades as the edge it is: joined,
    // the sides took on its downward look wherever the angle was a little less sharp.
    let floor: Vec<Vec3> = points.iter().map(|p| *p + Vec3::Y * 5e-4).collect();
    shell.skin.boarded(&floor, &bottom);
    // Extend the deck through rising sheer so pointed bows and sterns are never hollow.
    let deck_target = form.deck_m - form.deck_drop_m;
    let deck: Vec<Vec3> = (0..=HULL_RINGS)
        .flat_map(|k| {
            let u = ring_u(k);
            let x = u * half_l;
            let w = half_b * half_beam_share(form, u);
            let (top, bottom) = (sheer_m(form, u), bottom_m(form, u, draft));
            let y = deck_target.max(bottom + 0.05).min(top - 0.02).max(bottom);
            let t = ((y - bottom) / (top - bottom).max(1e-4)).clamp(0.0, 1.0);
            let z = w * (form.chine + (1.0 - form.chine) * t) * 0.98;
            [Vec3::new(x, y, -z), Vec3::new(x, y, z)]
        })
        .collect();
    let deck_tris: Vec<[usize; 3]> = (0..HULL_RINGS)
        .flat_map(|k| {
            let a = 2 * k;
            [[a, a + 2, a + 3], [a, a + 3, a + 1]]
        })
        .collect();
    shell.deck.boarded(&deck, &deck_tris);
    shell
}

/// A round hull (the quffa): a bowl of [`BOWL_SIDES`] segments from the keel to a rim at the
/// deck's height, its widest at the rim, with a flat floor inside just under the rim.
fn bowl(hull: &Hull, form: &HullForm) -> Shell {
    let radius = (hull.length_m.min(hull.beam_m) / 2.0) as f32;
    let draft = hull.draft_m as f32;
    let mut points = vec![Vec3::new(0.0, -draft, 0.0)];
    for r in 1..=BOWL_RINGS {
        let t = r as f32 / BOWL_RINGS as f32;
        // A shallow bowl: wide at the bottom, rounding up to the rim.
        let ring_r = radius * (1.0 - (1.0 - t).powi(2) * 0.6);
        let y = -draft + (form.deck_m + draft) * t.powf(1.6);
        for s in 0..BOWL_SIDES {
            let a = std::f32::consts::TAU * s as f32 / BOWL_SIDES as f32;
            points.push(Vec3::new(ring_r * a.cos(), y, ring_r * a.sin()));
        }
    }
    let ring = |r: usize, s: usize| 1 + (r - 1) * BOWL_SIDES + s % BOWL_SIDES;
    let mut tris = Vec::new();
    for s in 0..BOWL_SIDES {
        tris.push([0, ring(1, s + 1), ring(1, s)]);
        for r in 1..BOWL_RINGS {
            tris.push([ring(r, s), ring(r, s + 1), ring(r + 1, s + 1)]);
            tris.push([ring(r, s), ring(r + 1, s + 1), ring(r + 1, s)]);
        }
    }
    // The floor.
    let floor_y = form.deck_m - form.deck_drop_m;
    let centre = points.len();
    points.push(Vec3::new(0.0, floor_y, 0.0));
    for s in 0..BOWL_SIDES {
        let a = std::f32::consts::TAU * s as f32 / BOWL_SIDES as f32;
        points.push(Vec3::new(
            0.95 * radius * a.cos(),
            floor_y,
            0.95 * radius * a.sin(),
        ));
    }
    for s in 0..BOWL_SIDES {
        tris.push([centre, centre + 1 + (s + 1) % BOWL_SIDES, centre + 1 + s]);
    }
    let mut shell = Shell::default();
    shell.skin.boarded(&points, &tris);
    shell
}

/// A mast's sail about the mast's axis (the local origin at the mast's foot on deck), and the
/// yards, booms and battens that spread it.
#[derive(Default)]
pub struct Sail {
    pub cloth: Builder,
    /// Per-position `[belly_give, leech_flutter]` weights matching `cloth.positions()`.
    pub cloth_uv: Vec<[f32; 2]>,
    /// Per-position `[span_m, travel_phase]` matching `cloth.positions()`.
    pub cloth_span: Vec<[f32; 2]>,
    pub yards: Builder,
}

/// Emits a `(cols + 1) × (rows + 1)` grid of sail cloth vertices with per-vertex animation
/// weights `(belly_give, leech_flutter)` and travel phase.
fn add_quad_sail(
    sail: &mut Sail,
    cols: usize,
    rows: usize,
    span_m: f32,
    eval: impl Fn(f32, f32) -> (Vec3, f32, f32, f32),
) {
    let mut pts = Vec::with_capacity((cols + 1) * (rows + 1));
    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        for c in 0..=cols {
            let s = c as f32 / cols as f32;
            let (p, belly, leech, phase) = eval(s, t);
            pts.push(p);
            sail.cloth_uv.push([belly, leech]);
            sail.cloth_span.push([span_m, phase]);
        }
    }
    let stride = cols + 1;
    let mut tris = Vec::with_capacity(cols * rows * 2);
    for r in 0..rows {
        for c in 0..cols {
            let i = r * stride + c;
            tris.push([i, i + 1, i + stride + 1]);
            tris.push([i, i + stride + 1, i + stride]);
        }
    }
    sail.cloth.add(&pts, &tris);
}

/// Emits a subdivided triangular sail with tack `a`, head/peak `b`, and clew `c`. Edges stay pinned
/// (`belly_give = 0` on all three edges) while `leech_flutter` peaks along the free leech `bc`.
#[expect(
    clippy::too_many_arguments,
    reason = "explicit triangular sail geometry"
)]
fn add_tri_sail(
    sail: &mut Sail,
    steps: usize,
    span_m: f32,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    belly_dir: Vec3,
    camber_m: f32,
) {
    let mut pts = Vec::new();
    let mut row_start = Vec::with_capacity(steps + 1);
    for r in 0..=steps {
        row_start.push(pts.len());
        let cols = steps - r;
        let u = r as f32 / steps as f32;
        for k in 0..=cols {
            let v = k as f32 / steps as f32;
            let w = (1.0 - u - v).max(0.0);
            let belly = (27.0 * u * v * w).clamp(0.0, 1.0);
            let leech = (4.0 * u * v).clamp(0.0, 1.0) * (1.0 - w);
            pts.push(a * w + b * u + c * v + belly_dir * (camber_m * belly));
            sail.cloth_uv.push([belly, leech]);
            sail.cloth_span.push([span_m, v]);
        }
    }
    let mut tris = Vec::with_capacity(steps * steps);
    for r in 0..steps {
        let lo = row_start[r];
        let hi = row_start[r + 1];
        let cols = steps - r;
        for k in 0..cols {
            tris.push([lo + k, lo + k + 1, hi + k]);
            if k + 1 < cols {
                tris.push([lo + k + 1, hi + k + 1, hi + k]);
            }
        }
    }
    sail.cloth.add(&pts, &tris);
}

/// Adds the sail of `rig`.
pub fn sail(sail: &mut Sail, rig: &Rig) {
    use std::f32::consts::PI;
    match *rig {
        Rig::None => {}
        Rig::Square {
            width_m,
            height_m,
            foot_m,
        } => {
            let w = width_m / 2.0;
            add_quad_sail(sail, 5, 6, width_m, |s, t| {
                let ss = (PI * s).sin().max(0.0);
                let st = (PI * t).sin().max(0.0);
                let belly = ss * st;
                let leech = (st * (1.0 - ss) + 0.55 * (1.0 - t) * (1.0 - t) * ss).clamp(0.0, 1.0);
                let p = Vec3::new(
                    0.15 + 0.08 * width_m * belly,
                    foot_m + height_m * t,
                    -w + width_m * s,
                );
                (p, belly, leech, 1.0 - t)
            });
            let top = foot_m + height_m + 0.08;
            sail.yards.cuboid(
                Vec3::new(0.15, top, 0.0),
                Vec3::new(0.16, 0.16, width_m + 0.4),
                Quat::IDENTITY,
            );
        }
        Rig::SquareStack {
            width_m,
            height_m,
            foot_m,
            courses,
        } => {
            // Courses one over another on their yards, each narrower than the one below.
            let mut foot = foot_m;
            for k in 0..courses {
                let narrow = 0.82f32.powi(k as i32);
                let course_h = height_m * if k == 0 { 1.0 } else { 0.85 };
                self::sail(
                    sail,
                    &Rig::Square {
                        width_m: width_m * narrow,
                        height_m: course_h,
                        foot_m: foot,
                    },
                );
                foot += course_h + 0.3;
            }
        }
        Rig::Lug {
            width_m,
            height_m,
            foot_m,
            battens,
        } => {
            // Fore-and-aft along the hull, its luff a little ahead of the mast, its head peaked
            // up aft; two rows per batten panel keep every batten pinned rigidly.
            let n = battens.max(1) as usize;
            let fore = 0.25 * width_m;
            let corner = |s: f32, t: f32| {
                let x = fore - width_m * s;
                let peak = 0.25 * height_m * s * t;
                Vec3::new(x, foot_m + height_m * t + peak, 0.1)
            };
            add_quad_sail(sail, 4, n * 2, width_m, |s, t| {
                let panel_mid = (PI * t * n as f32).sin().abs();
                let belly = 0.65 * (PI * s).sin().max(0.0) * panel_mid;
                let leech = 0.55 * s * s * panel_mid;
                (corner(s, t), belly, leech, s)
            });
            for k in 0..=n {
                let t = k as f32 / n as f32;
                sail.yards.prism(corner(0.0, t), corner(1.0, t), 0.06);
            }
        }
        Rig::Sloop { height_m: h } => {
            // Sheet the boom out and give each sail a shallow belly.
            let tack = Vec3::new(0., 0.11, 0.) * h;
            let clew = Vec3::new(-0.32, 0.11, 0.085) * h;
            sail.yards.prism(tack, clew, 0.004 * h);
            add_tri_sail(
                sail,
                5,
                0.35 * h,
                tack,
                Vec3::Y * (0.98 * h),
                clew,
                Vec3::Z,
                0.025 * h,
            );
            add_tri_sail(
                sail,
                4,
                0.30 * h,
                Vec3::new(0.3, 0.035, 0.) * h,
                Vec3::new(0.01, 0.83, 0.) * h,
                Vec3::new(0.035, 0.09, 0.05) * h,
                Vec3::Z,
                0.02 * h,
            );
        }
        Rig::Gaff {
            height_m: h,
            boom_m,
            jib_m,
        } => {
            // The boom sheeted out a little, the gaff peaked up aft and twisted further out;
            // each sail with a shallow belly.
            let tack = Vec3::new(0., 0.1 * h, 0.);
            let clew = Vec3::new(-boom_m, 0.12 * h, 0.22 * boom_m);
            let throat = Vec3::new(0., 0.7 * h, 0.);
            let peak = Vec3::new(-0.85 * boom_m, 0.97 * h, 0.3 * boom_m);
            sail.yards.prism(tack, clew, 0.005 * h);
            sail.yards.prism(throat, peak, 0.004 * h);
            add_quad_sail(sail, 5, 5, boom_m, |s, t| {
                let bot = tack.lerp(clew, s);
                let top = throat.lerp(peak, s);
                let belly = (PI * s).sin().max(0.0) * (PI * t).sin().max(0.0);
                let leech = s * s * (PI * t).sin().max(0.0);
                (
                    bot.lerp(top, t) + Vec3::Z * (0.03 * h * belly),
                    belly,
                    leech,
                    s,
                )
            });
            if jib_m > 0. {
                add_tri_sail(
                    sail,
                    4,
                    jib_m,
                    Vec3::new(jib_m, 0.04 * h, 0.),
                    Vec3::new(0.02 * h, 0.78 * h, 0.),
                    Vec3::new(0.15 * jib_m, 0.1 * h, 0.12 * jib_m),
                    Vec3::Z,
                    0.02 * h,
                );
            }
        }
        Rig::Lateen {
            yard_m,
            foot_m,
            peak_m,
        } => {
            // A triangle under a long yard slung from low forward to high aft.
            let tack = Vec3::new(0.45 * yard_m, foot_m, 0.1);
            let peak = Vec3::new(-0.55 * yard_m, foot_m + peak_m, 0.1);
            let clew = Vec3::new(-0.35 * yard_m, foot_m, 0.1);
            add_tri_sail(sail, 6, yard_m, tack, peak, clew, Vec3::Z, 0.035 * yard_m);
            sail.yards.prism(tack - (peak - tack) * 0.05, peak, 0.08);
        }
    }
}

/// Parts of one colour on one timber: a mesh.
pub struct Piece {
    pub colour: usize,
    /// `None` where the colour isn't wood's.
    pub timber: Option<Timber>,
    pub part: Part,
}

/// What a kit draws (module docs): the body's parts (the hull, spars, cabins, deckhouses and
/// funnels) and each mast's sail with its foot (local).
pub struct KitGeometry {
    pub body: Vec<Piece>,
    pub sails: Vec<(Sail, Vec3)>,
    /// One oar (from its thole at the origin out along `+z` and down into the water) and where
    /// each one is pinned, with its side (−1 port, 1 starboard): drawn one by one so they row.
    pub oars: Option<(Piece, Vec<(Vec3, f32)>)>,
    /// The stern wheel about its axle (along `z` at the origin) and its centre: it turns.
    pub wheel: Option<(Piece, Vec3)>,
}

/// The body's pieces as they are built.
pub(super) struct Body<'a> {
    pub(super) kit: &'a VesselKit,
    pieces: Vec<Piece>,
}

impl<'a> Body<'a> {
    pub(super) fn new(kit: &'a VesselKit) -> Self {
        let pieces = Vec::new();
        Self { kit, pieces }
    }

    pub(super) fn pieces(self) -> Vec<Piece> {
        self.pieces
    }

    /// `timber`, if `colour` is a wood's.
    fn timber(&self, colour: usize, timber: Timber) -> Option<Timber> {
        self.kit.colours[colour].wood.map(|coat| match coat {
            Coat::Clear => timber,
            Coat::Opaque => Timber {
                wood: Wood::Painted,
                ..timber
            },
        })
    }

    fn on(&mut self, colour: usize, timber: Timber) -> &mut Part {
        let timber = self.timber(colour, timber);
        let same = |p: &Piece| p.colour == colour && p.timber == timber;
        let k = self.pieces.iter().position(same).unwrap_or_else(|| {
            self.pieces.push(Piece {
                colour,
                timber,
                part: Part::default(),
            });
            self.pieces.len() - 1
        });
        &mut self.pieces[k].part
    }

    pub(super) fn boards(&mut self, colour: usize) -> &mut Part {
        self.on(colour, self.kit.boards())
    }

    pub(super) fn spars(&mut self, colour: usize) -> &mut Part {
        self.on(colour, SPAR)
    }
}

/// Paddles round a stern wheel.
const WHEEL_PADDLES: usize = 8;
/// A rope's radius in the rigging (m).
const ROPE_M: f32 = 0.04;

/// An oar of `length_m` from its thole (the origin) out to starboard and down into the water,
/// dropping `drop_share` of its length.
pub fn oar(length_m: f32, drop_share: f32) -> Part {
    let mut b = Part::default();
    let dir = Vec3::new(0.0, -drop_share, (1.0 - drop_share * drop_share).sqrt());
    let along = Quat::from_rotation_arc(Vec3::Z, dir);
    // The loom (square, as cheap as a prism is not) and the blade, a board on its outer part.
    b.beam(
        dir * (length_m * 0.4),
        Vec3::new(0.09, 0.09, length_m * 0.8),
        along,
        dir,
    );
    b.beam(
        dir * (length_m * 0.85),
        Vec3::new(0.04, 0.3, length_m * 0.3),
        along,
        dir,
    );
    b
}

/// A stern wheel of `radius_m` and `width_m` about its axle (along `z` at the origin): its
/// hub, a rim each side and [`WHEEL_PADDLES`] paddle boards.
pub fn wheel(radius_m: f32, width_m: f32) -> Part {
    let mut b = Part::default();
    let half = Vec3::Z * (width_m / 2.0);
    b.spar(-half, half, radius_m * 0.2);
    for side in [-1.0, 1.0] {
        let at = half * side * 0.96;
        b.spar(at - Vec3::Z * 0.1, at + Vec3::Z * 0.1, radius_m);
    }
    for k in 0..WHEEL_PADDLES {
        let turn = Quat::from_rotation_z(std::f32::consts::TAU * k as f32 / WHEEL_PADDLES as f32);
        b.beam(
            turn * Vec3::new(0.0, radius_m * 0.62, 0.0),
            Vec3::new(0.12, radius_m * 0.76, width_m * 0.92),
            turn,
            Vec3::Z,
        );
    }
    b
}

/// How far lettering stands off the plates (m).
const LETTERING_M: f32 = 0.08;

/// The hull's name down both sides, to be read from the ship's left to the right on either.
fn hull_name(body: &mut Body, h: &Hull, name: &HullName) {
    let form = body.kit.form;
    let half_l = h.length_m as f32 / 2.0;
    let half = length(name.word) / 2.0;
    for side in [-1.0, 1.0f32] {
        for piece in pieces(name.word) {
            // To someone who looks at the starboard side the prow is on the right.
            let corners = piece.map(|p| {
                let u = name.at + side * (p.x - half) * name.height_m / half_l;
                let (rail, down) = side_at(h, &form, u, side);
                let y = name.foot_m + p.y * name.height_m;
                rail + down * ((rail.y - y) / -down.y) + Vec3::Z * (side * LETTERING_M)
            });
            body.boards(name.colour)
                .boarded(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
}

/// The deck's detail: container stacks, a tanker's pipe runs, or a liner's windows.
fn deck_detail(body: &mut Body, (half_l, half_b): (f32, f32), deck: f32) {
    let kit = body.kit;
    match kit.detail {
        DeckDetail::Plain | DeckDetail::Cruise(_) => {}
        DeckDetail::Containers => {
            // Three tiers of grouped stacks with alleys between the bays.
            for bay in 0..9 {
                for row in 0..4 {
                    let tiers = 2 + (bay + row) % 2;
                    for tier in 0..tiers {
                        let colour = 2 + (bay * 3 + row + tier * 2) % 4;
                        body.boards(colour).block(
                            Vec3::new(
                                (-0.61 + bay as f32 * 0.165) * half_l,
                                deck + 2.2 + tier as f32 * 4.5,
                                (row as f32 - 1.5) * 0.44 * half_b,
                            ),
                            Vec3::new(half_l * 0.15, 4.4, half_b * 0.42),
                        );
                    }
                }
            }
        }
        DeckDetail::Pipes => {
            for z in [-0.32, 0., 0.32] {
                let offset = Vec3::new(0., deck + 1.2, z * half_b);
                body.spars(2).spar(
                    offset - Vec3::X * half_l * 0.62,
                    offset + Vec3::X * half_l * 0.8,
                    0.65,
                );
            }
            for i in -2..=3 {
                let offset = Vec3::new(i as f32 * half_l * 0.22, deck + 2.3, 0.);
                body.spars(2).spar(
                    offset - Vec3::Z * half_b * 0.78,
                    offset + Vec3::Z * half_b * 0.78,
                    0.46,
                );
            }
        }
        DeckDetail::Passenger { steam } => {
            let roof = kit.funnels[0].base_m;
            for side in [-1., 1.] {
                for i in -4..=4 {
                    let x = i as f32 * half_l * 0.12;
                    body.boards(5).block(
                        Vec3::new(x, deck + roof - 1.6, side * half_b * 0.86),
                        Vec3::new(half_l * 0.089, 1.55, half_b * 0.19),
                    );
                }
                // Flush, double-sided panes on the promenade's dark bands.
                for c in kit.cabins.iter().filter(|c| c.colour == 3) {
                    let count = if steam { 24 } else { 32 };
                    for i in 0..count {
                        if (i * 7 + (c.base_m as usize)).is_multiple_of(5) {
                            continue;
                        }
                        let u = (i as f32 + 0.5) / count as f32 * 2. - 1.;
                        let centre = Vec3::new(
                            (c.at + u * c.length_share) * half_l,
                            deck + c.base_m + 0.52,
                            side * (half_b * c.beam_share + 0.035),
                        );
                        let dx = Vec3::X * 0.62;
                        let dy = Vec3::Y * 0.36;
                        body.boards(4).boarded(
                            &[
                                centre - dx - dy,
                                centre + dx - dy,
                                centre + dx + dy,
                                centre - dx + dy,
                            ],
                            &[[0, 1, 2], [0, 2, 3]],
                        );
                    }
                }
            }
        }
    }
}

/// The kit's geometry for `hull` (module docs).
pub fn kit_geometry(kit: &VesselKit, h: &Hull) -> KitGeometry {
    let mut body = Body::new(kit);
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let deck = kit.form.deck_m;
    if kit.twin || kit.outrigger.is_some() {
        // A narrow hull (two, joined by a deck, for a double canoe; one, with a float on booms
        // to starboard, for an outrigger) inside the beam.
        let narrow = Hull {
            beam_m: h.beam_m * 0.32,
            ..*h
        };
        let one = hull(&narrow, &kit.form);
        let offsets: &[f32] = if kit.twin { &[-0.66, 0.66] } else { &[-0.45] };
        for z in offsets {
            let at = Vec3::Z * (z * half_b);
            body.on(kit.hull_colour, kit.strakes).append(&one.skin, at);
            body.boards(kit.deck_colour).append(&one.deck, at);
        }
        if kit.twin {
            body.boards(kit.spar_colour).block(
                Vec3::new(0.0, deck + 0.1, 0.0),
                Vec3::new(0.5 * h.length_m as f32, 0.2, 1.5 * half_b),
            );
        }
    } else {
        let one = hull(h, &kit.form);
        body.on(kit.hull_colour, kit.strakes)
            .append(&one.skin, Vec3::ZERO);
        body.boards(kit.deck_colour).append(&one.deck, Vec3::ZERO);
    }
    // Banks of oars along the middle of the hull, pinned at the gunwale or below it.
    let oars = kit.oars.as_ref().map(|oars| {
        let mut pins = Vec::new();
        for k in 0..oars.per_side {
            let u = OARED_SHARE * (2.0 * (k as f32 + 0.5) / oars.per_side as f32 - 1.0);
            for side in [-1.0f32, 1.0] {
                let (rail, down) = side_at(h, &kit.form, u, side);
                pins.push((rail + down * oars.ports_m, side));
            }
        }
        let oar = Piece {
            colour: kit.spar_colour,
            timber: body.timber(kit.spar_colour, SPAR),
            part: oar(oars.length_m, oars.drop_share),
        };
        (oar, pins)
    });
    if let Some(shields) = &kit.shields {
        for k in 0..shields.per_side {
            for side in [-1.0f32, 1.0] {
                let (mut face, mut boss) = (Part::default(), Part::default());
                longship::shield(&mut face, &mut boss, (h, &kit.form), shields, (k, side));
                let colour = shields.colours[k as usize % 2];
                body.boards(colour).append(&face, Vec3::ZERO);
                body.boards(shields.boss_colour).append(&boss, Vec3::ZERO);
            }
        }
    }
    if let Some(dragon) = &kit.dragon {
        let tip = |u: f32| Vec3::new(u * half_l, sheer_m(&kit.form, u), 0.0);
        let (mut carving, mut trim) = (Part::default(), Part::default());
        longship::dragon(&mut carving, &mut trim, [tip(1.0), tip(-1.0)]);
        body.spars(kit.spar_colour).append(&carving, Vec3::ZERO);
        body.boards(dragon.trim_colour).append(&trim, Vec3::ZERO);
    }
    // An outrigger's float on booms to starboard.
    if let Some(float_colour) = kit.outrigger {
        let float_len = 0.6 * h.length_m as f32;
        let z = half_b * 0.85;
        body.spars(float_colour).beam(
            Vec3::new(0.0, 0.1, z),
            Vec3::new(float_len, 0.35, 0.35),
            Quat::IDENTITY,
            Vec3::X,
        );
        for x in [-0.2 * half_l, 0.2 * half_l] {
            body.spars(float_colour).beam(
                Vec3::new(x, deck + 0.1, 0.2 * half_b),
                Vec3::new(0.15, 0.12, 1.3 * half_b),
                Quat::IDENTITY,
                Vec3::Z,
            );
        }
    }
    for c in &kit.cabins {
        let size = Vec3::new(
            c.length_share * h.length_m as f32,
            c.height_m,
            c.beam_share * h.beam_m as f32,
        );
        body.boards(c.colour).block(
            Vec3::new(
                c.at * half_l,
                deck - kit.form.deck_drop_m + c.base_m + size.y / 2.0,
                0.0,
            ),
            size,
        );
    }
    if let Some(name) = &kit.name {
        hull_name(&mut body, h, name);
    }
    match kit.detail {
        DeckDetail::Cruise(design) => cruise::fit_out(&mut body, design, h),
        _ => deck_detail(&mut body, (half_l, half_b), deck),
    }
    for f in &kit.funnels {
        let foot = Vec3::new(f.at * half_l, deck + f.base_m, f.z_share * half_b);
        body.spars(f.colour)
            .spar(foot, foot + Vec3::Y * f.height_m, f.radius_m);
    }
    // A wheel of paddles across the stern.
    let wheel = kit.paddle_wheel.as_ref().map(|w| {
        let centre = Vec3::new(-half_l + w.radius_m, w.radius_m * 0.55, 0.0);
        let wheel = Piece {
            colour: w.colour,
            timber: body.timber(w.colour, SPAR),
            part: wheel(w.radius_m, 2.0 * w.width_share * half_b),
        };
        (wheel, centre)
    });
    let mut sails = Vec::new();
    let rigged: Vec<_> = kit
        .masts
        .iter()
        .filter(|m| m.rig != Rig::None)
        .map(|m| m.at)
        .collect();
    for m in &kit.masts {
        let foot = Vec3::new(m.at * half_l, deck, 0.0);
        let head = foot + Vec3::Y * m.height_m;
        // Stepped on the deck, which may lie below the rail.
        let step = foot - Vec3::Y * kit.form.deck_drop_m;
        body.spars(kit.spar_colour).spar(step, head, m.radius_m);
        let mut s = Sail::default();
        sail(&mut s, &m.rig);
        if !s.cloth.is_empty() {
            sails.push((s, foot));
        }
        if m.rig != Rig::None {
            rigging(body.spars(kit.spar_colour), kit, h, m, &rigged);
        }
    }
    if let Some(oar) = &kit.steering_oar {
        // Over the starboard quarter, raking down astern into the water.
        let top = Vec3::new(-0.35 * half_l, deck + 0.4, 0.8 * half_b);
        let blade = Vec3::new(-0.95 * half_l, -0.4, 0.85 * half_b);
        let len = top.distance(blade);
        let end = top + (blade - top) * (oar.length_share * h.length_m as f32 / len).min(1.0);
        body.spars(kit.spar_colour).spar(top, end, 0.07);
    }
    KitGeometry {
        body: body.pieces,
        sails,
        oars,
        wheel,
    }
}

/// A sailing mast's standing rigging into `b`: a shroud each side from near its head down to
/// the gunwale a little aft, a forestay to the prow (or to the deck short of the next mast
/// forward) and, on the aftmost mast, a backstay to the stern. `rigged` is every sailing
/// mast's place along the hull.
fn rigging(b: &mut Part, kit: &VesselKit, h: &Hull, m: &super::kits::Mast, rigged: &[f32]) {
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let form = &kit.form;
    let gunwale = |u: f32, side: f32| {
        let u = u.clamp(-0.95, 0.95);
        let w = if kit.twin || kit.outrigger.is_some() {
            half_b * 0.3
        } else {
            half_b * half_beam_share(form, u)
        };
        Vec3::new(u * half_l, sheer_m(form, u), side * w * 0.95)
    };
    let foot = Vec3::new(m.at * half_l, form.deck_m, 0.0);
    let head = foot + Vec3::Y * (m.height_m * 0.97);
    let hounds = foot + Vec3::Y * (m.height_m * 0.85);
    let aft = (m.at - 0.06).max(-0.95);
    for side in [-1.0, 1.0] {
        b.spar(hounds, gunwale(aft, side), ROPE_M);
    }
    let ahead = rigged
        .iter()
        .copied()
        .filter(|&a| a > m.at + 1e-3)
        .fold(f32::MAX, f32::min);
    let stay = if ahead == f32::MAX {
        gunwale(0.95, 0.0)
    } else {
        let u = m.at + 0.75 * (ahead - m.at);
        Vec3::new(u * half_l, sheer_m(form, u), 0.0)
    };
    b.spar(head, stay, ROPE_M);
    if rigged.iter().all(|&a| a >= m.at - 1e-3) {
        b.spar(head, gunwale(-0.92, 0.0), ROPE_M);
    }
}

/// The highest point of the kit's masts, funnels and cabins above the waterline, and its foot's
/// `x` (local): what the fly's mast capsule stands on.
pub fn tallest(kit: &VesselKit, h: &Hull) -> (f32, f32) {
    let half_l = h.length_m as f32 / 2.0;
    let deck = kit.form.deck_m;
    let mut best = (deck, 0.0);
    for m in &kit.masts {
        best = best.max_by_height((deck + m.height_m, m.at * half_l));
    }
    for f in &kit.funnels {
        best = best.max_by_height((deck + f.base_m + f.height_m, f.at * half_l));
    }
    for c in &kit.cabins {
        best = best.max_by_height((
            deck - kit.form.deck_drop_m + c.base_m + c.height_m,
            c.at * half_l,
        ));
    }
    best
}

trait ByHeight {
    fn max_by_height(self, other: Self) -> Self;
}

impl ByHeight for (f32, f32) {
    fn max_by_height(self, other: Self) -> Self {
        if other.0 > self.0 { other } else { self }
    }
}

/// Triangle counts, for the draw budget.
pub fn triangle_count(mesh: &Mesh) -> usize {
    match mesh.indices() {
        Some(Indices::U32(i)) => i.len() / 3,
        Some(Indices::U16(i)) => i.len() / 3,
        None => mesh.count_vertices() / 3,
    }
}
