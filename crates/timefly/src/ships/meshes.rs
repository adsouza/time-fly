//! Vessel geometry, generated in code from a type's kit ([`super::kits`], M5 plan Tasks 13 and
//! 20): the hull from its form (a planked or reed hull swept up at the ends, a square-ended junk,
//! a round quffa), the spars, cabins, deckhouses, funnels and paddle wheels as boxes and prisms,
//! and each mast's sail (square, battened lug, lateen) about the mast's axis, so the shell can
//! sway it.
//!
//! Local axes: `+x` toward the prow, `+y` up, `+z` to starboard; the waterline's centre at the
//! origin. Every part keeps within the hull's `±length / 2` and `±beam / 2` (a steering oar or a
//! yard may reach a little past the sides, as the real ones did), and the hull reaches the
//! draft below the water. Faces are flat-shaded, every triangle its own vertices.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::maritime::Hull;

use super::kits::{DeckDetail, Ends, HullForm, Rig, VesselKit};

/// Rings along a long hull, stern to prow.
const HULL_RINGS: usize = 24;
/// Segments round a round hull, and its rings from the keel to the rim.
const BOWL_SIDES: usize = 16;
const BOWL_RINGS: usize = 3;
/// Sides of a mast, oar or funnel prism.
const PRISM_SIDES: usize = 6;

/// Triangles in flat-shaded positions, built up part by part.
#[derive(Default, Clone)]
pub struct Builder {
    positions: Vec<Vec3>,
    triangles: Vec<[usize; 3]>,
}

impl Builder {
    /// Adds `points` and triangles indexing them (from 0).
    pub(crate) fn add(&mut self, points: &[Vec3], triangles: &[[usize; 3]]) {
        let base = self.positions.len();
        self.positions.extend_from_slice(points);
        self.triangles
            .extend(triangles.iter().map(|t| t.map(|i| base + i)));
    }

    /// A box of `size` centred at `centre`, turned by `rotation`.
    pub fn cuboid(&mut self, centre: Vec3, size: Vec3, rotation: Quat) {
        let h = size / 2.0;
        let corner =
            |x: f32, y: f32, z: f32| centre + rotation * Vec3::new(x * h.x, y * h.y, z * h.z);
        let p: Vec<Vec3> = [
            (-1., -1., -1.),
            (1., -1., -1.),
            (1., 1., -1.),
            (-1., 1., -1.),
            (-1., -1., 1.),
            (1., -1., 1.),
            (1., 1., 1.),
            (-1., 1., 1.),
        ]
        .iter()
        .map(|&(x, y, z)| corner(x, y, z))
        .collect();
        self.add(
            &p,
            &[
                [0, 2, 1],
                [0, 3, 2],
                [4, 5, 6],
                [4, 6, 7],
                [0, 1, 5],
                [0, 5, 4],
                [3, 7, 6],
                [3, 6, 2],
                [0, 4, 7],
                [0, 7, 3],
                [1, 2, 6],
                [1, 6, 5],
            ],
        );
    }

    /// A closed prism of `radius` from `a` to `b` ([`PRISM_SIDES`] sides).
    pub fn prism(&mut self, a: Vec3, b: Vec3, radius: f32) {
        let axis = (b - a).normalize_or(Vec3::Y);
        let side = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(side).normalize() * radius;
        let v = axis.cross(u).normalize() * radius;
        let mut p = Vec::new();
        for k in 0..PRISM_SIDES {
            let t = std::f32::consts::TAU * k as f32 / PRISM_SIDES as f32;
            let r = u * t.cos() + v * t.sin();
            p.push(a + r);
            p.push(b + r);
        }
        p.push(a);
        p.push(b);
        let (ca, cb) = (2 * PRISM_SIDES, 2 * PRISM_SIDES + 1);
        let mut tris = Vec::new();
        for k in 0..PRISM_SIDES {
            let (i, j) = (2 * k, 2 * ((k + 1) % PRISM_SIDES));
            tris.push([i, j, j + 1]);
            tris.push([i, j + 1, i + 1]);
            tris.push([ca, j, i]);
            tris.push([cb, i + 1, j + 1]);
        }
        self.add(&p, &tris);
    }

    /// A quad strip grid of `rows × cols` cells over `at(s, t)` for `s, t` in `[0, 1]`.
    fn sheet(&mut self, rows: usize, cols: usize, at: impl Fn(f32, f32) -> Vec3) {
        let mut p = Vec::new();
        for r in 0..=rows {
            for c in 0..=cols {
                p.push(at(c as f32 / cols as f32, r as f32 / rows as f32));
            }
        }
        let idx = |r: usize, c: usize| r * (cols + 1) + c;
        let mut tris = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                tris.push([idx(r, c), idx(r, c + 1), idx(r + 1, c + 1)]);
                tris.push([idx(r, c), idx(r + 1, c + 1), idx(r + 1, c)]);
            }
        }
        self.add(&p, &tris);
    }

    /// Appends `other` moved by `offset`.
    pub fn append_shifted(&mut self, other: &Builder, offset: Vec3) {
        let moved: Vec<Vec3> = other.positions.iter().map(|p| *p + offset).collect();
        self.add(&moved, &other.triangles);
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn positions(&self) -> &[Vec3] {
        &self.positions
    }

    pub fn mesh(&self) -> Mesh {
        flat_mesh(&self.positions, &self.triangles)
    }
}

/// A mesh from positions and triangles, with flat normals per face (every triangle its own
/// vertices).
fn flat_mesh(positions: &[Vec3], triangles: &[[usize; 3]]) -> Mesh {
    let mut p = Vec::with_capacity(triangles.len() * 3);
    let mut n = Vec::with_capacity(triangles.len() * 3);
    for t in triangles {
        let [a, b, c] = t.map(|i| positions[i]);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for v in [a, b, c] {
            p.push(v.to_array());
            n.push(normal.to_array());
        }
    }
    let uv = vec![[0.0, 0.0]; p.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// The hull's half-beam at `u` (−1 stern, 1 prow) as a share of the half-beam: full amidships,
/// drawing in toward the ends to `form.end_share`.
pub fn half_beam_share(form: &HullForm, u: f32) -> f32 {
    (1.0 - u.abs().powf(form.fineness))
        .max(0.0)
        .sqrt()
        .max(form.end_share)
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
/// `form.flat_to` of the half-length.
pub fn bottom_m(form: &HullForm, u: f32, draft: f32) -> f32 {
    let t = ((u.abs() - form.flat_to) / (1.0 - form.flat_to).max(1e-3)).clamp(0.0, 1.0);
    -draft + (draft + 0.3 * form.deck_m.min(1.0)) * t * t
}

/// The hull (module docs) into `b`.
pub fn hull(b: &mut Builder, hull: &Hull, form: &HullForm) {
    match form.ends {
        Ends::Round => bowl(b, hull, form),
        Ends::Pointed | Ends::Square => long_hull(b, hull, form),
    }
}

/// A long hull: rings of four points (port sheer, port chine, starboard chine, starboard sheer)
/// from stern to prow, joined into the two sides and the bottom, closed at square ends by a
/// transom, with a deck between the sheers where they run level. Drawn two-sided.
fn long_hull(b: &mut Builder, hull: &Hull, form: &HullForm) {
    let (half_l, half_b, draft) = (
        hull.length_m as f32 / 2.0,
        hull.beam_m as f32 / 2.0,
        hull.draft_m as f32,
    );
    let ring_u = |k: usize| -1.0 + 2.0 * k as f32 / HULL_RINGS as f32;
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
    let mut tris = Vec::new();
    for k in 0..HULL_RINGS {
        let (a, c) = (4 * k, 4 * (k + 1));
        for s in 0..3 {
            tris.push([a + s, c + s, c + s + 1]);
            tris.push([a + s, c + s + 1, a + s + 1]);
        }
    }
    if form.ends == Ends::Square {
        for a in [0, 4 * HULL_RINGS] {
            tris.push([a, a + 1, a + 2]);
            tris.push([a, a + 2, a + 3]);
        }
    }
    b.add(&points, &tris);
    // The deck, wherever the sheer is within 0.3 m of the deck's height.
    let level: Vec<usize> = (0..=HULL_RINGS)
        .filter(|&k| sheer_m(form, ring_u(k)) < form.deck_m + 0.3)
        .collect();
    for w in level.windows(2) {
        if w[1] != w[0] + 1 {
            continue;
        }
        let deck: Vec<Vec3> = w
            .iter()
            .flat_map(|&k| {
                let (p, q) = (points[4 * k], points[4 * k + 3]);
                [
                    Vec3::new(p.x, form.deck_m - form.deck_drop_m, p.z * 0.97),
                    Vec3::new(q.x, form.deck_m - form.deck_drop_m, q.z * 0.97),
                ]
            })
            .collect();
        b.add(&deck, &[[0, 2, 3], [0, 3, 1]]);
    }
}

/// A round hull (the quffa): a bowl of [`BOWL_SIDES`] segments from the keel to a rim at the
/// deck's height, its widest at the rim, with a flat floor inside just under the rim.
fn bowl(b: &mut Builder, hull: &Hull, form: &HullForm) {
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
    b.add(&points, &tris);
}

/// The sail of `rig` about its mast's axis (the local origin at the mast's foot on deck) into
/// `b`, its yard (and battens) with it.
pub fn sail(b: &mut Builder, rig: &Rig) {
    use std::f32::consts::PI;
    match *rig {
        Rig::None => {}
        Rig::Square {
            width_m,
            height_m,
            foot_m,
        } => {
            let w = width_m / 2.0;
            b.sheet(4, 6, |s, t| {
                let belly = 0.08 * width_m * (PI * s).sin() * (PI * t).sin();
                Vec3::new(0.15 + belly, foot_m + height_m * t, -w + width_m * s)
            });
            let top = foot_m + height_m + 0.08;
            b.cuboid(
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
                sail(
                    b,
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
            // up aft; flat between the battens.
            let fore = 0.25 * width_m;
            let corner = |s: f32, t: f32| {
                let x = fore - width_m * s;
                let peak = 0.25 * height_m * s * t;
                Vec3::new(x, foot_m + height_m * t + peak, 0.1)
            };
            b.sheet(battens.max(1) as usize, 2, corner);
            for k in 0..=battens.max(1) {
                let t = k as f32 / battens.max(1) as f32;
                b.prism(corner(0.0, t), corner(1.0, t), 0.06);
            }
        }
        Rig::Sloop { height_m: h } => {
            // Sheet the boom out and give each sail a shallow belly.
            let tack = Vec3::new(0., 0.11, 0.) * h;
            let clew = Vec3::new(-0.32, 0.11, 0.085) * h;
            b.prism(tack, clew, 0.004 * h);
            for (foot, head, corner) in [
                (tack, Vec3::Y * (0.98 * h), clew),
                (
                    Vec3::new(0.3, 0.035, 0.) * h,
                    Vec3::new(0.01, 0.83, 0.) * h,
                    Vec3::new(0.035, 0.09, 0.05) * h,
                ),
            ] {
                let belly = (foot + head + corner) / 3. + Vec3::Z * (0.025 * h);
                b.add(
                    &[foot, head, corner, belly],
                    &[[0, 1, 3], [1, 2, 3], [2, 0, 3]],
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
            b.add(&[tack, peak, clew], &[[0, 1, 2]]);
            b.prism(tack - (peak - tack) * 0.05, peak, 0.08);
        }
    }
}

/// What a kit draws (module docs), by colour: the body's parts as `(colour index, mesh)` (the
/// hull, spars, cabins, deckhouses and funnels, merged per colour) and each mast's sail with its
/// foot (local).
pub struct KitGeometry {
    pub body: Vec<(usize, Builder)>,
    pub sails: Vec<(Builder, Vec3)>,
}

/// The kit's geometry for `hull` (module docs).
pub fn kit_geometry(kit: &VesselKit, h: &Hull) -> KitGeometry {
    let colours = kit.colours.len();
    let mut body: Vec<Builder> = vec![Builder::default(); colours];
    let (half_l, half_b) = (h.length_m as f32 / 2.0, h.beam_m as f32 / 2.0);
    let deck = kit.form.deck_m;
    if kit.twin || kit.outrigger.is_some() {
        // A narrow hull (two, joined by a deck, for a double canoe; one, with a float on booms
        // to starboard, for an outrigger) inside the beam.
        let narrow = Hull {
            beam_m: h.beam_m * 0.32,
            ..*h
        };
        let mut one = Builder::default();
        hull(&mut one, &narrow, &kit.form);
        let offsets: &[f32] = if kit.twin { &[-0.66, 0.66] } else { &[-0.45] };
        for z in offsets {
            body[kit.hull_colour].append_shifted(&one, Vec3::Z * (z * half_b));
        }
        if kit.twin {
            body[kit.spar_colour].cuboid(
                Vec3::new(0.0, deck + 0.1, 0.0),
                Vec3::new(0.5 * h.length_m as f32, 0.2, 1.5 * half_b),
                Quat::IDENTITY,
            );
        }
    } else {
        hull(&mut body[kit.hull_colour], h, &kit.form);
    }
    if let Some(oars) = &kit.oars {
        // Banks of oars along the middle of the hull, out from the gunwale and down into the
        // water.
        for k in 0..oars.per_side {
            let u = -0.55 + 1.1 * (k as f32 + 0.5) / oars.per_side as f32;
            let w = half_b * half_beam_share(&kit.form, u);
            for side in [-1.0f32, 1.0] {
                let inboard = Vec3::new(u * half_l, sheer_m(&kit.form, u), side * w);
                let blade =
                    inboard + Vec3::new(-0.15, -0.55, side * 0.8).normalize() * oars.length_m;
                body[kit.spar_colour].prism(inboard, blade, 0.05);
            }
        }
    }
    // An outrigger's float on booms to starboard.
    if let Some(float_colour) = kit.outrigger {
        let float_len = 0.6 * h.length_m as f32;
        let z = half_b * 0.85;
        body[float_colour].cuboid(
            Vec3::new(0.0, 0.1, z),
            Vec3::new(float_len, 0.35, 0.35),
            Quat::IDENTITY,
        );
        for x in [-0.2 * half_l, 0.2 * half_l] {
            body[float_colour].cuboid(
                Vec3::new(x, deck + 0.1, 0.2 * half_b),
                Vec3::new(0.15, 0.12, 1.3 * half_b),
                Quat::IDENTITY,
            );
        }
    }
    for c in &kit.cabins {
        let size = Vec3::new(
            c.length_share * h.length_m as f32,
            c.height_m,
            c.beam_share * h.beam_m as f32,
        );
        body[c.colour].cuboid(
            Vec3::new(
                c.at * half_l,
                deck - kit.form.deck_drop_m + c.base_m + size.y / 2.0,
                0.0,
            ),
            size,
            Quat::IDENTITY,
        );
    }
    match kit.detail {
        DeckDetail::Plain => {}
        DeckDetail::Containers => {
            // Three tiers of grouped stacks with alleys between the bays.
            for bay in 0..9 {
                for row in 0..4 {
                    let tiers = 2 + (bay + row) % 2;
                    for tier in 0..tiers {
                        let colour = 2 + (bay * 3 + row + tier * 2) % 4;
                        body[colour].cuboid(
                            Vec3::new(
                                (-0.61 + bay as f32 * 0.165) * half_l,
                                deck + 2.2 + tier as f32 * 4.5,
                                (row as f32 - 1.5) * 0.44 * half_b,
                            ),
                            Vec3::new(half_l * 0.15, 4.4, half_b * 0.42),
                            Quat::IDENTITY,
                        );
                    }
                }
            }
        }
        DeckDetail::Pipes => {
            for z in [-0.32, 0., 0.32] {
                let offset = Vec3::new(0., deck + 1.2, z * half_b);
                body[2].prism(
                    offset - Vec3::X * half_l * 0.62,
                    offset + Vec3::X * half_l * 0.8,
                    0.65,
                );
            }
            for i in -2..=3 {
                let offset = Vec3::new(i as f32 * half_l * 0.22, deck + 2.3, 0.);
                body[2].prism(
                    offset - Vec3::Z * half_b * 0.78,
                    offset + Vec3::Z * half_b * 0.78,
                    0.46,
                );
            }
        }
        DeckDetail::Passenger { steam, cruise } => {
            let roof = kit.funnels[0].base_m;
            for side in [-1., 1.] {
                for i in -4..=4 {
                    let x = i as f32 * half_l * 0.12;
                    body[5].cuboid(
                        Vec3::new(x, deck + roof - 1.6, side * half_b * 0.86),
                        Vec3::new(half_l * 0.089, 1.55, half_b * 0.19),
                        Quat::IDENTITY,
                    );
                }
                // Flush, double-sided panes on the promenade's dark bands.
                for c in kit
                    .cabins
                    .iter()
                    .filter(|c| c.colour == if cruise { 6 } else { 3 })
                {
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
                        body[4].add(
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
    for f in &kit.funnels {
        let foot = Vec3::new(f.at * half_l, deck + f.base_m, f.z_share * half_b);
        body[f.colour].prism(foot, foot + Vec3::Y * f.height_m, f.radius_m);
    }
    if let Some(w) = &kit.paddle_wheel {
        // A drum of paddles across the stern.
        let x = -half_l + w.radius_m;
        let centre = Vec3::new(x, w.radius_m * 0.55, 0.0);
        body[w.colour].prism(
            centre - Vec3::Z * (w.width_share * half_b),
            centre + Vec3::Z * (w.width_share * half_b),
            w.radius_m,
        );
    }
    let mut sails = Vec::new();
    for m in &kit.masts {
        let foot = Vec3::new(m.at * half_l, deck, 0.0);
        body[kit.spar_colour].prism(foot, foot + Vec3::Y * m.height_m, m.radius_m);
        let mut s = Builder::default();
        sail(&mut s, &m.rig);
        if !s.is_empty() {
            sails.push((s, foot));
        }
    }
    if let Some(oar) = &kit.steering_oar {
        // Over the starboard quarter, raking down astern into the water.
        let top = Vec3::new(-0.35 * half_l, deck + 0.4, 0.8 * half_b);
        let blade = Vec3::new(-0.95 * half_l, -0.4, 0.85 * half_b);
        let len = top.distance(blade);
        let end = top + (blade - top) * (oar.length_share * h.length_m as f32 / len).min(1.0);
        body[kit.spar_colour].prism(top, end, 0.07);
    }
    KitGeometry {
        body: body
            .into_iter()
            .enumerate()
            .filter(|(_, b)| !b.is_empty())
            .collect(),
        sails,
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
